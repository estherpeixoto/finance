//! Handler dos bancos suportados na importação (espelha `server/api/importadores/index.get.ts`).

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::domain::importador::importadores;

/// Lista os bancos suportados (para o `<select>` de origem). `binario` diz ao cliente
/// para ler o arquivo em base64 (xlsx) em vez de texto (CSV).
pub async fn index() -> Json<Value> {
    let lista: Vec<Value> = importadores()
        .iter()
        .map(|i| json!({ "id": i.id, "nome": i.nome, "binario": i.binario }))
        .collect();
    Json(json!(lista))
}
