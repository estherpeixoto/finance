//! Handlers do recurso divisão (espelha `server/api/divisoes/*`).

use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::domain::divisao::{atualizar_divisao, marcar_recebido, remover_divisao};
use crate::domain::posse;
use crate::domain::registros::Divisao;
use crate::models::User;

/// Atualiza o valor de uma divisão: `{ valorCentavos }`.
pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Divisao>> {
    posse::divisao(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let valor_centavos = corpo
        .get("valorCentavos")
        .and_then(|v| v.as_i64())
        .filter(|&n| n > 0)
        .ok_or_else(|| laravel::abort_with(400, "Valor deve ser um inteiro em centavos > 0"))?;

    Ok(Json(atualizar_divisao(id, valor_centavos).await?))
}

/// Remove uma divisão.
pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    posse::divisao(id, user.id as i64).await?;
    remover_divisao(id).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Marca/desmarca uma divisão como recebida: `{ recebido: true|false }`.
pub async fn recebimento(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Divisao>> {
    posse::divisao(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let recebido = corpo
        .get("recebido")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe recebido: true|false"))?;

    Ok(Json(marcar_recebido(id, recebido).await?))
}
