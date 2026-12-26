//! Handlers do recurso conta fixa / template (espelha `server/api/contas-fixas/*`).

use laravel::db;
use laravel::http::Created;
use laravel::prelude::*;
use serde_json::Value;

use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::registros::ContaFixa;
use crate::domain::validacao::validar_dados_conta_fixa;


/// Lista as contas fixas ativas (templates), em ordem alfabética.
pub async fn index() -> laravel::Result<Json<Vec<ContaFixa>>> {
    Ok(Json(
        db::query!(
            "SELECT id, descricao, valor_padrao_centavos, dia_vencimento, categoria_id, arquivada_em, criado_em FROM conta_fixa WHERE arquivada_em IS NULL \
             ORDER BY descricao COLLATE \"C\" ASC"
        )
        .select_as::<ContaFixa>()
        .await?,
    ))
}

/// Cria uma conta fixa (template). A descrição é única (o vínculo).
pub async fn store(request: Request) -> laravel::Result<Created<ContaFixa>> {
    let corpo: Value = request.json()?;
    let dados = validar_dados_conta_fixa(&corpo).map_err(|e| laravel::abort_with(400, e))?;

    // ON CONFLICT DO NOTHING: sem linha ⇒ descrição já existe ⇒ 409 (nunca captura unique).
    let criada = db::query!(
        "INSERT INTO conta_fixa (descricao, valor_padrao_centavos, dia_vencimento, categoria_id) \
         VALUES ({dados.descricao}, {dados.valor_padrao_centavos}, {dados.dia_vencimento}, \
                 {dados.categoria_id}) \
         ON CONFLICT DO NOTHING RETURNING id, descricao, valor_padrao_centavos, dia_vencimento, categoria_id, arquivada_em, criado_em"
    )
    .insert_returning_as::<ContaFixa>()
    .await?
    .ok_or_else(|| laravel::abort_with(409, "Já existe uma conta com essa descrição"))?;

    Ok(Created(criada))
}

/// Edita uma conta fixa (template). Não mexe nas ocorrências já geradas.
pub async fn update(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<ContaFixa>> {
    let corpo: Value = request.json()?;
    let dados = validar_dados_conta_fixa(&corpo).map_err(|e| laravel::abort_with(400, e))?;

    let conflito = db::query!(
        "SELECT id FROM conta_fixa WHERE descricao = {dados.descricao} AND id <> {id}"
    )
    .scalar::<i64>()
    .await?
    .is_some();
    if conflito {
        return Err(laravel::abort_with(409, "Já existe uma conta com essa descrição"));
    }

    let atualizada = db::query!(
        "UPDATE conta_fixa SET descricao = {dados.descricao}, \
                valor_padrao_centavos = {dados.valor_padrao_centavos}, \
                dia_vencimento = {dados.dia_vencimento}, categoria_id = {dados.categoria_id} \
         WHERE id = {id} RETURNING id, descricao, valor_padrao_centavos, dia_vencimento, categoria_id, arquivada_em, criado_em"
    )
    .update_returning_as::<ContaFixa>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Conta não encontrada"))?;

    Ok(Json(atualizada))
}

/// Arquiva (pausa) ou reativa uma conta fixa. Body: `{ "arquivada": true|false }`.
pub async fn arquivamento(
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<ContaFixa>> {
    let corpo: Value = request.json()?;
    let arquivada = corpo
        .get("arquivada")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe arquivada: true|false"))?;
    let arquivada_em = if arquivada { Some(hoje_em_sao_paulo()?) } else { None };

    let atualizada = db::query!(
        "UPDATE conta_fixa SET arquivada_em = {arquivada_em} WHERE id = {id} RETURNING id, descricao, valor_padrao_centavos, dia_vencimento, categoria_id, arquivada_em, criado_em"
    )
    .update_returning_as::<ContaFixa>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Conta não encontrada"))?;

    Ok(Json(atualizada))
}
