//! Handlers do recurso compra (espelha `server/api/compras/*`).

use laravel::db;
use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use serde_json::Value;

use crate::domain::compra::{arquivar_compra, criar_compra, editar_compra, renomear_compra};
use crate::domain::registros::Compra;
use crate::domain::validacao::validar_dados_compra;

async fn categoria_existe(id: i64) -> laravel::Result<bool> {
    Ok(db::query!("SELECT id FROM categoria WHERE id = {id}").scalar::<i64>().await?.is_some())
}

async fn fatura_existe(id: i64) -> laravel::Result<bool> {
    Ok(db::query!("SELECT id FROM fatura WHERE id = {id}").scalar::<i64>().await?.is_some())
}

/// Cria uma compra (e suas parcelas).
pub async fn store(request: Request) -> laravel::Result<Created<Compra>> {
    let corpo: Value = request.json()?;
    let dados = validar_dados_compra(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    if !categoria_existe(dados.categoria_id).await? {
        return Err(laravel::abort_with(400, "Categoria não encontrada"));
    }
    if !fatura_existe(dados.fatura_id).await? {
        return Err(laravel::abort_with(400, "Fatura não encontrada"));
    }

    Ok(Created(criar_compra(&dados).await?))
}

/// Edita uma compra (recria as parcelas).
pub async fn update(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Compra>> {
    let corpo: Value = request.json()?;
    let dados = validar_dados_compra(&corpo).map_err(|erro| laravel::abort_with(400, erro))?;

    if db::query!("SELECT id FROM compra WHERE id = {id}").scalar::<i64>().await?.is_none() {
        return Err(laravel::abort_with(404, "Compra não encontrada"));
    }
    if !categoria_existe(dados.categoria_id).await? {
        return Err(laravel::abort_with(400, "Categoria não encontrada"));
    }
    if !fatura_existe(dados.fatura_id).await? {
        return Err(laravel::abort_with(400, "Fatura não encontrada"));
    }

    Ok(Json(editar_compra(id, &dados).await?))
}

/// Exclui uma compra; o cascade remove as parcelas. Faturas vazias permanecem.
pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<NoContent> {
    let removidas = db::query!("DELETE FROM compra WHERE id = {id}").delete().await?;
    if removidas == 0 {
        return Err(laravel::abort_with(404, "Compra não encontrada"));
    }
    Ok(NoContent)
}

/// Arquiva/desarquiva um lançamento (soft delete). Body: `{ "arquivar": true|false }`.
pub async fn arquivamento(
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Compra>> {
    let corpo: Value = request.json()?;
    let arquivar = corpo
        .get("arquivar")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe arquivar: true|false"))?;

    Ok(Json(arquivar_compra(id, arquivar).await?))
}

/// Atualiza só o nome fantasia (descricao). Body: `{ "descricao": "..." }`.
pub async fn nome(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Compra>> {
    let corpo: Value = request.json()?;
    let descricao =
        corpo.get("descricao").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if descricao.is_empty() {
        return Err(laravel::abort_with(400, "Descrição é obrigatória"));
    }

    Ok(Json(renomear_compra(id, &descricao).await?))
}
