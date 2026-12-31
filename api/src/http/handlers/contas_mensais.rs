//! Handlers do recurso conta do mês / ocorrência (espelha `server/api/contas-mensais/*`).

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::domain::datas::hoje_em_sao_paulo;
use crate::domain::divisao_conta::{
    DivisaoDaConta, ResumoDivisaoConta, criar_divisao_conta, divisoes_da_conta, dividir_igual_conta,
    reescalar_divisao_ao_mudar_valor, resumo_divisao_conta,
};
use crate::domain::posse;
use crate::domain::registros::{ContaMensal, DivisaoConta};
use crate::domain::validacao::validar_dados_divisao;
use crate::models::User;


/// Edita o valor da ocorrência de um mês; reescala as divisões na mesma proporção.
pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<ContaMensal>> {
    posse::conta_mensal(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let valor = corpo
        .get("valorCentavos")
        .and_then(|v| v.as_i64())
        .filter(|&n| n > 0)
        .ok_or_else(|| laravel::abort_with(400, "Valor deve ser um inteiro em centavos > 0"))?;

    db::transaction(async |_tx| {
        let atual = db::query!("SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em FROM conta_mensal WHERE id = {id} FOR UPDATE")
            .select_one_as::<ContaMensal>()
            .await?
            .ok_or_else(|| laravel::abort_with(404, "Conta não encontrada"))?;

        let atualizada = db::query!(
            "UPDATE conta_mensal SET valor_centavos = {valor} WHERE id = {id} RETURNING id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em"
        )
        .update_returning_as::<ContaMensal>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Conta não encontrada"))?;

        // Rule error (recebido > novo valor) aborta 400 e desfaz o update na mesma tx.
        reescalar_divisao_ao_mudar_valor(id, atual.valor_centavos, valor).await?;
        Ok(Json(atualizada))
    })
    .await
}

/// Marca/desmarca a conta do mês como paga. Body: `{ "paga": true|false }`.
pub async fn pagamento(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<ContaMensal>> {
    posse::conta_mensal(id, user.id as i64).await?;
    let corpo: Value = request.json()?;
    let paga = corpo
        .get("paga")
        .and_then(|v| v.as_bool())
        .ok_or_else(|| laravel::abort_with(400, "Informe paga: true|false"))?;
    let paga_em = if paga { Some(hoje_em_sao_paulo()?) } else { None };

    let atualizada = db::query!(
        "UPDATE conta_mensal SET paga_em = {paga_em} WHERE id = {id} RETURNING id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em"
    )
    .update_returning_as::<ContaMensal>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Conta não encontrada"))?;

    Ok(Json(atualizada))
}

#[derive(Serialize)]
pub struct DivisoesResposta {
    resumo: ResumoDivisaoConta,
    itens: Vec<DivisaoDaConta>,
}

/// Divisões de uma conta do mês: resumo + itens.
pub async fn divisoes_index(
    user: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<DivisoesResposta>> {
    posse::conta_mensal(id, user.id as i64).await?;
    let resumo = resumo_divisao_conta(id).await?; // 404 se a conta não existe
    let itens = divisoes_da_conta(id).await?;
    Ok(Json(DivisoesResposta { resumo, itens }))
}

/// Adiciona uma divisão a uma conta do mês: `{ pessoaId | nome, valorCentavos }`.
pub async fn divisoes_store(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<DivisaoConta>> {
    let uid = user.id as i64;
    posse::conta_mensal(id, uid).await?;
    let corpo: Value = request.json()?;
    let dados = validar_dados_divisao(&corpo).map_err(|e| laravel::abort_with(400, e))?;

    let criada =
        criar_divisao_conta(uid, id, dados.pessoa_id, dados.nome.as_deref(), dados.valor_centavos)
            .await?;
    Ok(Json(criada))
}

/// Divide a conta do mês igualmente. Body: `{ pessoaIds: number[], incluirMinhaParte }`
/// (padrão de `incluirMinhaParte` aqui é **true**).
pub async fn divisoes_igual(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Json<Vec<DivisaoDaConta>>> {
    let uid = user.id as i64;
    posse::conta_mensal(id, uid).await?;
    let corpo: Value = request.json()?;
    let Some(arr) = corpo.get("pessoaIds").and_then(|v| v.as_array()) else {
        return Err(laravel::abort_with(400, "pessoaIds deve ser uma lista de ids"));
    };
    if arr.iter().any(|x| x.as_i64().is_none()) {
        return Err(laravel::abort_with(400, "pessoaIds deve ser uma lista de ids"));
    }
    let pessoa_ids: Vec<i64> = arr.iter().map(|x| x.as_i64().unwrap()).collect();
    let incluir_minha_parte = corpo.get("incluirMinhaParte").and_then(|v| v.as_bool()) != Some(false);

    Ok(Json(dividir_igual_conta(uid, id, &pessoa_ids, incluir_minha_parte).await?))
}
