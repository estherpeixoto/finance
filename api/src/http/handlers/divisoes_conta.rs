//! Handlers do recurso divisão de conta (espelha `server/api/divisoes-conta/*`).

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::domain::divisao_conta::{
    atualizar_divisao_conta, marcar_recebido_conta, remover_divisao_conta,
};
use crate::domain::registros::DivisaoConta;

/// Atualiza o valor de uma divisão de conta: `{ valorCentavos }`.
pub async fn update(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<DivisaoConta>> {
    let corpo: Value = request.json()?;
    let valor = corpo
        .get("valorCentavos")
        .and_then(|v| v.as_i64())
        .filter(|&n| n > 0)
        .ok_or_else(|| laravel::abort_with(400, "Valor deve ser um inteiro em centavos > 0"))?;

    Ok(Json(atualizar_divisao_conta(id, valor).await?))
}

/// Remove uma divisão de conta.
pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    remover_divisao_conta(id).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Marca/desmarca uma divisão de conta como recebida: `{ recebido: true|false }`.
pub async fn recebimento(
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<DivisaoConta>> {
    let corpo: Value = request.json()?;
    let recebido = corpo
        .get("recebido")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe recebido: true|false"))?;

    Ok(Json(marcar_recebido_conta(id, recebido).await?))
}
