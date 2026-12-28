//! Handlers do recurso pessoa (espelha `server/api/pessoas/*`).

use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::divisao::totais_por_pessoa;
use crate::domain::divisao_conta::totais_por_pessoa_contas;
use crate::domain::meu_resumo::{MeuResumo, meu_resumo};
use crate::domain::posse;
use crate::domain::registros::Pessoa;
use crate::domain::relatorio_pessoa::{RelatorioPessoa, relatorio_da_pessoa};
use crate::models::User;

/// Lista as pessoas do usuário (para os seletores de divisão).
pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Pessoa>>> {
    let uid = user.id as i64;
    Ok(Json(
        db::query!(
            "SELECT id, nome, criado_em FROM pessoa WHERE user_id = {uid} \
             ORDER BY nome COLLATE \"C\" ASC"
        )
        .select_as::<Pessoa>()
        .await?,
    ))
}

/// Cadastra uma pessoa (find-or-create pelo nome único por dono — idempotente).
pub async fn store(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Pessoa>> {
    let uid = user.id as i64;
    let corpo: Value = request.json()?;
    let nome = corpo.get("nome").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if nome.is_empty() {
        return Err(laravel::abort_with(400, "Nome é obrigatório"));
    }

    if let Some(p) = db::query!(
        "SELECT id, nome, criado_em FROM pessoa WHERE nome = {nome} AND user_id = {uid}"
    )
    .select_one_as::<Pessoa>()
    .await?
    {
        return Ok(Json(p));
    }
    let inserida = db::query!(
        "INSERT INTO pessoa (user_id, nome) VALUES ({uid}, {nome}) \
         ON CONFLICT (user_id, nome) DO NOTHING RETURNING id, nome, criado_em"
    )
    .insert_returning_as::<Pessoa>()
    .await?;
    if let Some(p) = inserida {
        return Ok(Json(p));
    }
    // Corrida: outro inseriu entre o SELECT e o INSERT.
    db::query!("SELECT id, nome, criado_em FROM pessoa WHERE nome = {nome} AND user_id = {uid}")
        .select_one_as::<Pessoa>()
        .await?
        .map(Json)
        .ok_or_else(|| laravel::Error::msg("pessoa não encontrada após conflito"))
}

/// "Quanto eu devo, líquido" — a minha linha na tela de Pessoas.
pub async fn eu(user: Authenticated<User>) -> laravel::Result<Json<MeuResumo>> {
    let hoje = hoje_em_sao_paulo()?;
    Ok(Json(meu_resumo(user.id as i64, &hoje[0..7]).await?))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PessoaResumo {
    pessoa_id: i64,
    pessoa: String,
    a_receber_centavos: i64,
}

/// Pessoas com o total que devem (divisões em aberto de faturas + contas), maior primeiro.
/// As duas fontes são somadas em separado e unidas por pessoa (evita fan-out do join).
pub async fn resumo(user: Authenticated<User>) -> laravel::Result<Json<Vec<PessoaResumo>>> {
    let uid = user.id as i64;
    let hoje = hoje_em_sao_paulo()?;
    let mes = &hoje[0..7];

    let mut mapa: HashMap<i64, PessoaResumo> = HashMap::new();
    for r in totais_por_pessoa(uid).await? {
        mapa.insert(
            r.pessoa_id,
            PessoaResumo {
                pessoa_id: r.pessoa_id,
                pessoa: r.pessoa,
                a_receber_centavos: r.a_receber_centavos,
            },
        );
    }
    for r in totais_por_pessoa_contas(uid, mes).await? {
        mapa.entry(r.pessoa_id)
            .and_modify(|e| e.a_receber_centavos += r.a_receber_centavos)
            .or_insert(PessoaResumo {
                pessoa_id: r.pessoa_id,
                pessoa: r.pessoa,
                a_receber_centavos: r.a_receber_centavos,
            });
    }

    let mut lista: Vec<PessoaResumo> = mapa.into_values().collect();
    lista.sort_by(|a, b| {
        b.a_receber_centavos.cmp(&a.a_receber_centavos).then_with(|| a.pessoa.cmp(&b.pessoa))
    });
    Ok(Json(lista))
}

/// Relatório do que uma pessoa deve (faturas + contas da casa), agrupado por mês.
pub async fn lancamentos(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<RelatorioPessoa>> {
    if id <= 0 {
        return Err(laravel::abort_with(400, "id inválido"));
    }
    posse::pessoa(id, user.id as i64).await?;
    let hoje = hoje_em_sao_paulo()?;
    Ok(Json(relatorio_da_pessoa(id, &hoje[0..7]).await?))
}
