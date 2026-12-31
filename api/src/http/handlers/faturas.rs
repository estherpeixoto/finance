//! Handlers do recurso fatura (espelha `server/api/faturas/*`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::fatura::{
    LancamentoDaFatura, lancamentos_da_fatura, status_fatura, total_fatura,
};
use crate::domain::posse;
use crate::domain::registros::Fatura;
use crate::domain::validacao::validar_datas_fatura;
use crate::models::User;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CartaoResumo {
    id: i64,
    nome: String,
    cor: String,
}

#[derive(db::FromRow)]
struct CartaoResumoRow {
    id: i64,
    nome: String,
    cor: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaturaDetalhe {
    id: i64,
    cartao_id: i64,
    mes_referencia: String,
    data_fechamento: String,
    data_vencimento: String,
    paga_em: Option<String>,
    status: &'static str,
    total_centavos: i64,
    cartao: Option<CartaoResumo>,
    lancamentos: Vec<LancamentoDaFatura>,
    lancamentos_arquivados: Vec<LancamentoDaFatura>,
}

async fn obter_fatura(id: i64) -> laravel::Result<Fatura> {
    db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE id = {id}"
    )
    .select_one_as::<Fatura>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Fatura não encontrada"))
}

/// Detalhe de uma fatura: status derivado, total, cartão e lançamentos.
pub async fn show(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<FaturaDetalhe>> {
    posse::fatura(id, user.id as i64).await?;
    let fatura = obter_fatura(id).await?;
    let cartao = db::query!("SELECT id, nome, cor FROM cartao WHERE id = {fatura.cartao_id}")
        .select_one_as::<CartaoResumoRow>()
        .await?
        .map(|c| CartaoResumo { id: c.id, nome: c.nome, cor: c.cor });
    let hoje = hoje_em_sao_paulo()?;

    Ok(Json(FaturaDetalhe {
        status: status_fatura(&fatura.paga_em, &fatura.data_fechamento, &hoje),
        total_centavos: total_fatura(fatura.id).await?,
        cartao,
        lancamentos: lancamentos_da_fatura(fatura.id, false).await?,
        lancamentos_arquivados: lancamentos_da_fatura(fatura.id, true).await?,
        id: fatura.id,
        cartao_id: fatura.cartao_id,
        mes_referencia: fatura.mes_referencia,
        data_fechamento: fatura.data_fechamento,
        data_vencimento: fatura.data_vencimento,
        paga_em: fatura.paga_em,
    }))
}

/// Edita as datas de fechamento/vencimento (não altera mes_referencia).
pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Fatura>> {
    posse::fatura(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let dados = validar_datas_fatura(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    let atualizada = db::query!(
        "UPDATE fatura SET data_fechamento = {dados.data_fechamento}, \
                data_vencimento = {dados.data_vencimento} \
         WHERE id = {id} \
         RETURNING id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em"
    )
    .update_returning_as::<Fatura>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Fatura não encontrada"))?;

    Ok(Json(atualizada))
}

/// Marca/desmarca a fatura como paga. Body: `{ "paga": true|false }`.
pub async fn pagamento(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Fatura>> {
    posse::fatura(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let paga = corpo
        .get("paga")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe paga: true|false"))?;
    let paga_em = if paga { Some(hoje_em_sao_paulo()?) } else { None };

    let atualizada = db::query!(
        "UPDATE fatura SET paga_em = {paga_em} WHERE id = {id} \
         RETURNING id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em"
    )
    .update_returning_as::<Fatura>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Fatura não encontrada"))?;

    Ok(Json(atualizada))
}
