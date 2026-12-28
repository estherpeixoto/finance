//! Handler da importação de fatura (espelha `server/api/importacoes/index.post.ts`).

use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::domain::importacao::{DadosImportacao, importar_lancamentos};
use crate::domain::importador::obter_importador;

fn eh_data_iso(s: &str) -> bool {
    let b = s.as_bytes();
    s.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..].iter().all(u8::is_ascii_digit)
}

/// Importa uma fatura (CSV/xlsx) para um cartão. Idempotente. O vencimento define a
/// fatura-alvo: vem do corpo ou, se o arquivo o traz, dele.
pub async fn store(request: Request) -> laravel::Result<Json<Value>> {
    let corpo: Value = request.json()?;

    let origem = corpo.get("origem").and_then(|v| v.as_str()).unwrap_or("");
    let importador =
        obter_importador(origem).ok_or_else(|| laravel::abort_with(400, "Banco não suportado"))?;

    let cartao_id = match corpo.get("cartaoId").and_then(|v| v.as_i64()) {
        Some(id) if id > 0 => id,
        _ => return Err(laravel::abort_with(400, "Cartão é obrigatório")),
    };

    let conteudo = corpo.get("conteudo").and_then(|v| v.as_str()).unwrap_or("");
    if conteudo.trim().is_empty() {
        return Err(laravel::abort_with(400, "Arquivo vazio"));
    }

    if db::query!("SELECT id FROM cartao WHERE id = {cartao_id}").scalar::<i64>().await?.is_none() {
        return Err(laravel::abort_with(400, "Cartão não encontrado"));
    }

    let parsed = (importador.parse)(conteudo).map_err(|e| laravel::abort_with(400, e))?;
    if parsed.linhas.is_empty() {
        return Err(laravel::abort_with(400, "Nenhum lançamento reconhecido no arquivo"));
    }

    // Vencimento: o informado tem prioridade; senão, o detectado no arquivo.
    let vencimento_corpo =
        corpo.get("vencimento").and_then(|v| v.as_str()).map(str::trim).unwrap_or("").to_string();
    let vencimento = if !vencimento_corpo.is_empty() {
        vencimento_corpo
    } else {
        parsed.vencimento_detectado.clone().unwrap_or_default()
    };
    if !eh_data_iso(&vencimento) {
        return Err(laravel::abort_with(400, "Vencimento deve ser YYYY-MM-DD"));
    }

    let total = parsed.linhas.len() as i64;
    let resultado = importar_lancamentos(DadosImportacao {
        cartao_id,
        vencimento: vencimento.clone(),
        origem: origem.to_string(),
        linhas: parsed.linhas,
    })
    .await?;

    Ok(Json(json!({
        "importados": resultado.importados,
        "duplicados": resultado.duplicados,
        "ignoradas": parsed.ignoradas,
        "total": total,
        "vencimento": vencimento,
    })))
}
