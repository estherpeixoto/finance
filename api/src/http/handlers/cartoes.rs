//! Handlers do recurso cartão (espelha `server/api/cartoes/*`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Created;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::fatura::{
    LancamentoRecente, fatura_aberta, limite_disponivel, status_fatura, total_fatura,
    ultimos_lancamentos,
};
use crate::domain::posse;
use crate::domain::registros::{Cartao, Fatura};
use crate::domain::validacao::validar_dados_cartao;
use crate::models::User;

/// Lista os cartões do usuário, mais antigos primeiro.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Cartao>>> {
    let uid = user.id as i64;
    let cartoes = db::query!(
        "SELECT id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento, criado_em \
         FROM cartao WHERE user_id = {uid} ORDER BY criado_em ASC, id ASC"
    )
    .select_as::<Cartao>()
    .await?;
    Ok(Json(cartoes))
}

/// Cria um cartão.
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Created<Cartao>> {
    let uid = user.id as i64;
    let corpo: Value = request.json()?;
    let dados = validar_dados_cartao(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    let criado = db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, {dados.nome}, {dados.cor}, {dados.limite_centavos}, {dados.dia_fechamento}, \
                 {dados.dia_vencimento}) \
         RETURNING id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento, criado_em"
    )
    .insert_returning_as::<Cartao>()
    .await?
    .ok_or_else(|| laravel::Error::msg("insert de cartão não retornou linha"))?;

    Ok(Created(criado))
}

/// Edita um cartão existente.
pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Cartao>> {
    let uid = user.id as i64;
    posse::cartao(id, uid).await?;
    let corpo: Value = request.json()?;
    let dados = validar_dados_cartao(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    let atualizado = db::query!(
        "UPDATE cartao SET nome = {dados.nome}, cor = {dados.cor}, \
                limite_centavos = {dados.limite_centavos}, \
                dia_fechamento = {dados.dia_fechamento}, dia_vencimento = {dados.dia_vencimento} \
         WHERE id = {id} AND user_id = {uid} \
         RETURNING id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento, criado_em"
    )
    .update_returning_as::<Cartao>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Cartão não encontrado"))?;

    Ok(Json(atualizado))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CabecalhoCartao {
    id: i64,
    nome: String,
    cor: String,
    limite_centavos: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FaturaAbertaResumo {
    id: i64,
    cartao_id: i64,
    mes_referencia: String,
    data_fechamento: String,
    data_vencimento: String,
    paga_em: Option<String>,
    status: &'static str,
    total_centavos: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProximaFaturaResumo {
    id: i64,
    mes_referencia: String,
    total_centavos: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumoCartao {
    cartao: CabecalhoCartao,
    fatura_aberta: FaturaAbertaResumo,
    limite_disponivel_centavos: i64,
    comprometido_futuro_centavos: i64,
    proximas_faturas: Vec<ProximaFaturaResumo>,
    ultimos_lancamentos: Vec<LancamentoRecente>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaturaComStatus {
    id: i64,
    cartao_id: i64,
    mes_referencia: String,
    data_fechamento: String,
    data_vencimento: String,
    paga_em: Option<String>,
    status: &'static str,
    total_centavos: i64,
}

/// Faturas de um cartão, com status derivado. Garante que a fatura aberta exista.
pub async fn faturas(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Vec<FaturaComStatus>>> {
    posse::cartao(id, user.id as i64).await?;

    let hoje = hoje_em_sao_paulo()?;
    fatura_aberta(id, &hoje).await?; // cria a fatura aberta se ainda não existir

    let faturas = db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE cartao_id = {id} ORDER BY data_vencimento ASC"
    )
    .select_as::<Fatura>()
    .await?;

    let mut resposta = Vec::with_capacity(faturas.len());
    for f in faturas {
        let status = status_fatura(&f.paga_em, &f.data_fechamento, &hoje);
        let total_centavos = total_fatura(f.id).await?;
        resposta.push(FaturaComStatus {
            id: f.id,
            cartao_id: f.cartao_id,
            mes_referencia: f.mes_referencia,
            data_fechamento: f.data_fechamento,
            data_vencimento: f.data_vencimento,
            paga_em: f.paga_em,
            status,
            total_centavos,
        });
    }
    Ok(Json(resposta))
}

/// Resumo da Home: fatura aberta, limite disponível, próximas faturas e últimos lançamentos.
pub async fn resumo(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<ResumoCartao>> {
    let uid = user.id as i64;
    let cartao = db::query!(
        "SELECT id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento, criado_em \
         FROM cartao WHERE id = {id} AND user_id = {uid}"
    )
    .select_one_as::<Cartao>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Cartão não encontrado"))?;

    let hoje = hoje_em_sao_paulo()?;
    let aberta = fatura_aberta(id, &hoje).await?;

    // Faturas não pagas com vencimento após a aberta → próximas + comprometido futuro.
    let futuras = db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE cartao_id = {id} AND data_vencimento > {aberta.data_vencimento} \
             AND paga_em IS NULL \
         ORDER BY data_vencimento ASC"
    )
    .select_as::<Fatura>()
    .await?;

    let mut comprometido_futuro_centavos = 0_i64;
    let mut proximas_faturas = Vec::new();
    for (indice, f) in futuras.iter().enumerate() {
        let total = total_fatura(f.id).await?;
        comprometido_futuro_centavos += total;
        if indice < 3 {
            proximas_faturas.push(ProximaFaturaResumo {
                id: f.id,
                mes_referencia: f.mes_referencia.clone(),
                total_centavos: total,
            });
        }
    }

    let status = status_fatura(&aberta.paga_em, &aberta.data_fechamento, &hoje);
    let total_aberta = total_fatura(aberta.id).await?;

    Ok(Json(ResumoCartao {
        cartao: CabecalhoCartao {
            id: cartao.id,
            nome: cartao.nome,
            cor: cartao.cor,
            limite_centavos: cartao.limite_centavos,
        },
        fatura_aberta: FaturaAbertaResumo {
            id: aberta.id,
            cartao_id: aberta.cartao_id,
            mes_referencia: aberta.mes_referencia,
            data_fechamento: aberta.data_fechamento,
            data_vencimento: aberta.data_vencimento,
            paga_em: aberta.paga_em,
            status,
            total_centavos: total_aberta,
        },
        limite_disponivel_centavos: limite_disponivel(id).await?,
        comprometido_futuro_centavos,
        proximas_faturas,
        ultimos_lancamentos: ultimos_lancamentos(id, 5).await?,
    }))
}
