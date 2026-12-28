//! Handlers do recurso contas do mês (espelha `server/api/contas/*`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::domain::conta_fixa::{ContaDoMes, TotaisDoMes, contas_do_mes, totais_do_mes};
use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::importar_contas_fixas::{importar_contas_fixas, parse_contas_csv};
use crate::models::User;

#[laravel::query]
pub struct ContasQuery {
    mes: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContasResposta {
    mes: String,
    contas: Vec<ContaDoMes>,
    #[serde(flatten)]
    totais: TotaisDoMes,
}

fn eh_mes(s: &str) -> bool {
    s.len() == 7
        && s.as_bytes()[4] == b'-'
        && s[0..4].bytes().all(|b| b.is_ascii_digit())
        && s[5..7].bytes().all(|b| b.is_ascii_digit())
}

/// Contas (ocorrências) de um mês `YYYY-MM` (padrão: mês de hoje em SP). Gera as
/// ocorrências do mês se ainda não existirem (lazy, idempotente).
pub async fn index(
    user: Authenticated<User>,
    Query(q): Query<ContasQuery>,
) -> laravel::Result<Json<ContasResposta>> {
    let hoje = hoje_em_sao_paulo()?;
    let mes = match q.mes {
        Some(ref s) if eh_mes(s) => s.clone(),
        _ => hoje[0..7].to_string(),
    };

    let contas = contas_do_mes(user.id as i64, &mes, &hoje).await?;
    let totais = totais_do_mes(&contas);
    Ok(Json(ContasResposta { mes, contas, totais }))
}

#[derive(db::FromRow)]
struct DescRow {
    descricao: String,
}

/// Importa contas fixas de um CSV. Sem `confirmar`: devolve a prévia (novas/vinculadas),
/// sem gravar. Com `confirmar: true`: grava (find-or-create por descrição).
pub async fn importacao(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let uid = user.id as i64;
    let corpo: Value = request.json()?;
    let conteudo = corpo.get("conteudo").and_then(|v| v.as_str()).unwrap_or("");
    if conteudo.trim().is_empty() {
        return Err(laravel::abort_with(400, "Arquivo vazio"));
    }

    let linhas = parse_contas_csv(conteudo).map_err(|e| laravel::abort_with(400, e))?;
    if linhas.is_empty() {
        return Err(laravel::abort_with(400, "Nenhuma conta reconhecida no arquivo"));
    }

    // conta_fixa é pequena; lê as descrições do usuário e classifica em memória.
    let existentes: std::collections::HashSet<String> =
        db::query!("SELECT descricao FROM conta_fixa WHERE user_id = {uid}")
            .select_as::<DescRow>()
            .await?
            .into_iter()
            .map(|r| r.descricao)
            .collect();

    let previa: Vec<Value> = linhas
        .iter()
        .map(|l| {
            json!({
                "descricao": l.descricao,
                "valorPadraoCentavos": l.valor_padrao_centavos,
                "diaVencimento": l.dia_vencimento,
                "nova": !existentes.contains(&l.descricao),
            })
        })
        .collect();
    let novas = previa.iter().filter(|l| l["nova"] == json!(true)).count();
    let atualizadas = previa.len() - novas;

    if corpo.get("confirmar").and_then(|v| v.as_bool()) != Some(true) {
        return Ok(Json(json!({
            "preview": true,
            "linhas": previa,
            "novas": novas,
            "atualizadas": atualizadas,
            "total": linhas.len(),
        })));
    }

    let resultado = importar_contas_fixas(uid, &linhas).await?;
    Ok(Json(json!({
        "preview": false,
        "novas": resultado.novas,
        "atualizadas": resultado.atualizadas,
        "total": resultado.total,
    })))
}
