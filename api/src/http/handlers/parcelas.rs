//! Handlers do recurso parcela/lançamento (espelha `server/api/parcelas/*`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::domain::divisao::{
    DivisaoDaParcela, ResumoDivisao, criar_divisao, dividir_igual, divisoes_da_parcela,
    resumo_divisao_parcela,
};
use crate::domain::posse;
use crate::domain::registros::Divisao;
use crate::domain::validacao::validar_dados_divisao;
use crate::models::User;

#[derive(db::FromRow)]
struct LinhaDetalhe {
    parcela_id: i64,
    numero: i64,
    valor_centavos: i64,
    compra_id: i64,
    descricao: String,
    titulo_original: Option<String>,
    num_parcelas: i64,
    data_compra: Option<String>,
    origem: Option<String>,
    arquivada_em: Option<String>,
    categoria: String,
    fatura_id: i64,
    mes_referencia: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CompraDetalhe {
    id: i64,
    descricao: String,
    titulo_original: Option<String>,
    num_parcelas: i64,
    data_compra: Option<String>,
    origem: Option<String>,
    arquivada: bool,
    arquivada_em: Option<String>,
    categoria: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FaturaRef {
    id: i64,
    mes_referencia: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParcelaDetalhe {
    parcela_id: i64,
    numero: i64,
    valor_centavos: i64,
    compra: CompraDetalhe,
    fatura: FaturaRef,
    divisao: ResumoDivisao,
}

/// Detalhe de um lançamento (parcela): dados da compra + fatura + resumo da divisão.
pub async fn show(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<ParcelaDetalhe>> {
    posse::parcela(id, user.id as i64).await?;
    let linha = db::query!(
        "SELECT p.id AS parcela_id, p.numero, p.valor_centavos, \
                c.id AS compra_id, c.descricao, c.titulo_original, c.num_parcelas, \
                c.data_compra, c.origem, c.arquivada_em, cat.nome AS categoria, \
                f.id AS fatura_id, f.mes_referencia \
         FROM parcela p \
         INNER JOIN compra c ON c.id = p.compra_id \
         INNER JOIN categoria cat ON cat.id = c.categoria_id \
         INNER JOIN fatura f ON f.id = p.fatura_id \
         WHERE p.id = {id}"
    )
    .select_one_as::<LinhaDetalhe>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Lançamento não encontrado"))?;

    let divisao = resumo_divisao_parcela(id).await?;

    Ok(Json(ParcelaDetalhe {
        parcela_id: linha.parcela_id,
        numero: linha.numero,
        valor_centavos: linha.valor_centavos,
        compra: CompraDetalhe {
            id: linha.compra_id,
            descricao: linha.descricao,
            titulo_original: linha.titulo_original,
            num_parcelas: linha.num_parcelas,
            data_compra: linha.data_compra,
            origem: linha.origem,
            arquivada: linha.arquivada_em.is_some(),
            arquivada_em: linha.arquivada_em,
            categoria: linha.categoria,
        },
        fatura: FaturaRef { id: linha.fatura_id, mes_referencia: linha.mes_referencia },
        divisao,
    }))
}

#[derive(Serialize)]
pub struct DivisoesResposta {
    resumo: ResumoDivisao,
    itens: Vec<DivisaoDaParcela>,
}

/// Divisões de uma linha da fatura (parcela): resumo + itens.
pub async fn divisoes_index(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<DivisoesResposta>> {
    posse::parcela(id, user.id as i64).await?;
    let resumo = resumo_divisao_parcela(id).await?;
    let itens = divisoes_da_parcela(id).await?;
    Ok(Json(DivisoesResposta { resumo, itens }))
}

/// Adiciona uma divisão a uma parcela: `{ pessoaId | nome, valorCentavos }`.
pub async fn divisoes_store(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Divisao>> {
    let uid = user.id as i64;
    posse::parcela(id, uid).await?;
    let corpo: Value = request.json()?;
    let dados = validar_dados_divisao(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    let criada =
        criar_divisao(uid, id, dados.pessoa_id, dados.nome.as_deref(), dados.valor_centavos).await?;
    Ok(Json(criada))
}

/// Divide a parcela em partes iguais. Body: `{ pessoaIds: number[], incluirMinhaParte: bool }`.
pub async fn divisoes_igual(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Vec<DivisaoDaParcela>>> {
    let uid = user.id as i64;
    posse::parcela(id, uid).await?;
    let corpo: Value = request.json()?;
    let lista = corpo.get("pessoaIds").and_then(|v| v.as_array());
    let valido = match lista {
        Some(a) if !a.is_empty() => a.iter().all(|x| x.as_i64().is_some_and(|n| n > 0)),
        _ => false,
    };
    if !valido {
        return Err(laravel::abort_with(400, "Informe as pessoas (pessoaIds)"));
    }
    let pessoa_ids: Vec<i64> = lista.unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
    let incluir_minha_parte = corpo.get("incluirMinhaParte").and_then(|v| v.as_bool()) == Some(true);

    Ok(Json(dividir_igual(uid, id, &pessoa_ids, incluir_minha_parte).await?))
}
