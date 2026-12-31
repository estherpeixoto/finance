//! Divisão das contas da casa (espelha `server/utils/divisaoConta.ts`).
//!
//! Espelha `divisao.rs` (o "a receber" da fatura), mas ligado à `conta_mensal`. Duas
//! regras próprias, porque a conta se repete todo mês:
//!  - **Persistência (carry-forward)**: ao materializar um mês novo, as partes são
//!    copiadas da ocorrência anterior e reescaladas na proporção (`copiar_divisao_para_novo_mes`).
//!  - **Propagação**: mexer na divisão de um mês reescreve, na mesma proporção, os meses
//!    seguintes ainda não pagos nem com parte recebida (`propagar_adiante`).

use laravel::db;
use serde::Serialize;

use super::datas::{hoje_em_sao_paulo, mes_seguinte};
use super::divisao::resolver_pessoa;
use super::rateio::{ratear, reescalar_partes};
use super::registros::{ContaMensal, DivisaoConta};

#[derive(db::FromRow)]
struct Parte {
    pessoa_id: i64,
    valor_centavos: i64,
}

#[derive(db::FromRow)]
struct LinhaReescala {
    id: i64,
    valor_centavos: i64,
    recebido_em: Option<String>,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DivisaoDaConta {
    pub id: i64,
    pub pessoa_id: i64,
    pub pessoa: String,
    pub valor_centavos: i64,
    pub recebido_em: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumoDivisaoConta {
    pub valor_centavos: i64,
    pub dividido_centavos: i64,
    pub a_receber_centavos: i64,
    pub sua_parte_centavos: i64,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalPorPessoaConta {
    pub pessoa_id: i64,
    pub pessoa: String,
    pub a_receber_centavos: i64,
}

async fn carregar_conta_mensal(conta_mensal_id: i64) -> laravel::Result<ContaMensal> {
    db::query!(
        "SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em \
         FROM conta_mensal WHERE id = {conta_mensal_id}"
    )
    .select_one_as::<ContaMensal>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Conta do mês {conta_mensal_id} não encontrada")))
}

/// Carrega e trava a `conta_mensal` (FOR UPDATE) para as checagens soma≤valor.
async fn travar_conta_mensal(conta_mensal_id: i64) -> laravel::Result<ContaMensal> {
    db::query!(
        "SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em \
         FROM conta_mensal WHERE id = {conta_mensal_id} FOR UPDATE"
    )
    .select_one_as::<ContaMensal>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Conta do mês {conta_mensal_id} não encontrada")))
}

async fn soma_divisoes(conta_mensal_id: i64, exceto: Option<i64>) -> laravel::Result<i64> {
    let total = if let Some(ex) = exceto {
        db::query!(
            "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao_conta \
             WHERE conta_mensal_id = {conta_mensal_id} AND id <> {ex}"
        )
        .scalar::<i64>()
        .await?
    } else {
        db::query!(
            "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao_conta \
             WHERE conta_mensal_id = {conta_mensal_id}"
        )
        .scalar::<i64>()
        .await?
    };
    Ok(total.unwrap_or(0))
}

async fn partes_da_conta_mensal(conta_mensal_id: i64) -> laravel::Result<Vec<Parte>> {
    db::query!(
        "SELECT pessoa_id, valor_centavos FROM divisao_conta \
         WHERE conta_mensal_id = {conta_mensal_id} ORDER BY id ASC"
    )
    .select_as::<Parte>()
    .await
}

async fn tem_parte_recebida(conta_mensal_id: i64) -> laravel::Result<bool> {
    Ok(db::query!(
        "SELECT id FROM divisao_conta \
         WHERE conta_mensal_id = {conta_mensal_id} AND recebido_em IS NOT NULL LIMIT 1"
    )
    .scalar::<i64>()
    .await?
    .is_some())
}

/// Reescreve a divisão dos meses seguintes da mesma conta, na proporção do mês de
/// origem, para o valor de cada mês. Pula meses pagos ou com parte recebida.
async fn propagar_adiante(conta_mensal_id: i64) -> laravel::Result<()> {
    let origem = carregar_conta_mensal(conta_mensal_id).await?;
    let partes = partes_da_conta_mensal(conta_mensal_id).await?;

    let posteriores = db::query!(
        "SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em \
         FROM conta_mensal \
         WHERE conta_fixa_id = {origem.conta_fixa_id} AND mes_referencia > {origem.mes_referencia}"
    )
    .select_as::<ContaMensal>()
    .await?;

    for alvo in posteriores {
        if alvo.paga_em.is_some() || tem_parte_recebida(alvo.id).await? {
            continue;
        }
        db::query!("DELETE FROM divisao_conta WHERE conta_mensal_id = {alvo.id}").delete().await?;
        if partes.is_empty() {
            continue;
        }
        let valores: Vec<i64> = partes.iter().map(|p| p.valor_centavos).collect();
        let escalados = reescalar_partes(&valores, origem.valor_centavos, alvo.valor_centavos);
        for (p, valor) in partes.iter().zip(escalados) {
            let (pessoa_id, alvo_id) = (p.pessoa_id, alvo.id);
            db::query!(
                "INSERT INTO divisao_conta (conta_mensal_id, pessoa_id, valor_centavos) \
                 VALUES ({alvo_id}, {pessoa_id}, {valor})"
            )
            .insert()
            .await?;
        }
    }
    Ok(())
}

/// Carry-forward: copia a divisão da ocorrência anterior (mês < o novo) para uma
/// `conta_mensal` recém-criada, reescalando na proporção. Sem origem, não faz nada.
pub async fn copiar_divisao_para_novo_mes(nova: &ContaMensal) -> laravel::Result<()> {
    let origem = db::query!(
        "SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em \
         FROM conta_mensal \
         WHERE conta_fixa_id = {nova.conta_fixa_id} AND mes_referencia < {nova.mes_referencia} \
         ORDER BY mes_referencia DESC LIMIT 1"
    )
    .select_one_as::<ContaMensal>()
    .await?;
    let Some(origem) = origem else { return Ok(()) };

    let partes = partes_da_conta_mensal(origem.id).await?;
    if partes.is_empty() {
        return Ok(());
    }
    let valores: Vec<i64> = partes.iter().map(|p| p.valor_centavos).collect();
    let escalados = reescalar_partes(&valores, origem.valor_centavos, nova.valor_centavos);
    for (p, valor) in partes.iter().zip(escalados) {
        let (pessoa_id, nova_id) = (p.pessoa_id, nova.id);
        db::query!(
            "INSERT INTO divisao_conta (conta_mensal_id, pessoa_id, valor_centavos) \
             VALUES ({nova_id}, {pessoa_id}, {valor})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

/// Reescala as partes em aberto ao mudar o valor do mês, mantendo a proporção. As já
/// recebidas ficam congeladas. Recusa se o novo valor não cobrir recebido + aberto.
pub async fn reescalar_divisao_ao_mudar_valor(
    conta_mensal_id: i64,
    valor_antigo: i64,
    valor_novo: i64,
) -> laravel::Result<()> {
    let linhas = db::query!(
        "SELECT id, valor_centavos, recebido_em FROM divisao_conta \
         WHERE conta_mensal_id = {conta_mensal_id} ORDER BY id ASC"
    )
    .select_as::<LinhaReescala>()
    .await?;

    let abertas: Vec<&LinhaReescala> = linhas.iter().filter(|l| l.recebido_em.is_none()).collect();
    let soma_recebidas: i64 =
        linhas.iter().filter(|l| l.recebido_em.is_some()).map(|l| l.valor_centavos).sum();
    let escalados = if abertas.is_empty() {
        Vec::new()
    } else {
        let valores: Vec<i64> = abertas.iter().map(|l| l.valor_centavos).collect();
        reescalar_partes(&valores, valor_antigo, valor_novo)
    };

    if soma_recebidas + escalados.iter().sum::<i64>() > valor_novo {
        return Err(laravel::abort_with(
            400,
            "O novo valor não cobre as partes já recebidas; ajuste a divisão primeiro",
        ));
    }

    for (l, valor) in abertas.iter().zip(escalados) {
        let id = l.id;
        db::query!("UPDATE divisao_conta SET valor_centavos = {valor} WHERE id = {id}")
            .update()
            .await?;
    }
    Ok(())
}

/// Divisões de uma ocorrência, com nome da pessoa e status derivado.
pub async fn divisoes_da_conta(conta_mensal_id: i64) -> laravel::Result<Vec<DivisaoDaConta>> {
    db::query!(
        "SELECT dc.id, dc.pessoa_id, p.nome AS pessoa, dc.valor_centavos, dc.recebido_em, \
                CASE WHEN dc.recebido_em IS NULL THEN 'em aberto' ELSE 'recebido' END AS status \
         FROM divisao_conta dc \
         INNER JOIN pessoa p ON p.id = dc.pessoa_id \
         WHERE dc.conta_mensal_id = {conta_mensal_id} \
         ORDER BY dc.id ASC"
    )
    .select_as::<DivisaoDaConta>()
    .await
}

/// Resumo de uma ocorrência: valor, dividido, a receber e a sua parte (resto).
pub async fn resumo_divisao_conta(conta_mensal_id: i64) -> laravel::Result<ResumoDivisaoConta> {
    let conta = carregar_conta_mensal(conta_mensal_id).await?;
    let dividido = soma_divisoes(conta_mensal_id, None).await?;
    let a_receber = db::query!(
        "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao_conta \
         WHERE conta_mensal_id = {conta_mensal_id} AND recebido_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(ResumoDivisaoConta {
        valor_centavos: conta.valor_centavos,
        dividido_centavos: dividido,
        a_receber_centavos: a_receber,
        sua_parte_centavos: conta.valor_centavos - dividido,
    })
}

/// Cria uma divisão; valida que a soma não ultrapassa o valor da conta. Propaga adiante.
pub async fn criar_divisao_conta(
    usuario_id: i64,
    conta_mensal_id: i64,
    pessoa_id: Option<i64>,
    nome: Option<&str>,
    valor_centavos: i64,
) -> laravel::Result<DivisaoConta> {
    db::transaction(async |_tx| {
        let conta = travar_conta_mensal(conta_mensal_id).await?;
        let pessoa = resolver_pessoa(usuario_id, pessoa_id, nome).await?;

        let ja_existe = db::query!(
            "SELECT id FROM divisao_conta \
             WHERE conta_mensal_id = {conta_mensal_id} AND pessoa_id = {pessoa.id}"
        )
        .scalar::<i64>()
        .await?
        .is_some();
        if ja_existe {
            return Err(laravel::abort_with(
                400,
                "Essa pessoa já está nesta divisão — edite o valor existente",
            ));
        }

        if soma_divisoes(conta_mensal_id, None).await? + valor_centavos > conta.valor_centavos {
            return Err(laravel::abort_with(400, "A soma das divisões ultrapassa o valor da conta"));
        }

        let criada = db::query!(
            "INSERT INTO divisao_conta (conta_mensal_id, pessoa_id, valor_centavos) \
             VALUES ({conta_mensal_id}, {pessoa.id}, {valor_centavos}) \
             RETURNING id, conta_mensal_id, pessoa_id, valor_centavos, recebido_em, criado_em"
        )
        .insert_returning_as::<DivisaoConta>()
        .await?
        .ok_or_else(|| laravel::Error::msg("insert de divisao_conta não retornou linha"))?;

        propagar_adiante(conta_mensal_id).await?;
        Ok(criada)
    })
    .await
}

/// Atualiza o valor de uma divisão; revalida a soma. Propaga adiante.
pub async fn atualizar_divisao_conta(id: i64, valor_centavos: i64) -> laravel::Result<DivisaoConta> {
    db::transaction(async |_tx| {
        let atual = db::query!(
            "SELECT id, conta_mensal_id, pessoa_id, valor_centavos, recebido_em, criado_em \
             FROM divisao_conta WHERE id = {id}"
        )
        .select_one_as::<DivisaoConta>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))?;

        let conta = travar_conta_mensal(atual.conta_mensal_id).await?;
        if soma_divisoes(atual.conta_mensal_id, Some(id)).await? + valor_centavos
            > conta.valor_centavos
        {
            return Err(laravel::abort_with(400, "A soma das divisões ultrapassa o valor da conta"));
        }

        let atualizada = db::query!(
            "UPDATE divisao_conta SET valor_centavos = {valor_centavos} WHERE id = {id} \
             RETURNING id, conta_mensal_id, pessoa_id, valor_centavos, recebido_em, criado_em"
        )
        .update_returning_as::<DivisaoConta>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))?;

        propagar_adiante(atual.conta_mensal_id).await?;
        Ok(atualizada)
    })
    .await
}

/// Remove uma divisão. Propaga adiante (a pessoa sai dos meses seguintes também).
pub async fn remover_divisao_conta(id: i64) -> laravel::Result<()> {
    db::transaction(async |_tx| {
        let atual = db::query!(
            "SELECT id, conta_mensal_id, pessoa_id, valor_centavos, recebido_em, criado_em \
             FROM divisao_conta WHERE id = {id}"
        )
        .select_one_as::<DivisaoConta>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))?;
        db::query!("DELETE FROM divisao_conta WHERE id = {id}").delete().await?;
        propagar_adiante(atual.conta_mensal_id).await?;
        Ok(())
    })
    .await
}

/// Marca/desmarca uma divisão como recebida (hoje em SP) ou desfaz. Não propaga.
pub async fn marcar_recebido_conta(id: i64, recebido: bool) -> laravel::Result<DivisaoConta> {
    let recebido_em = if recebido { Some(hoje_em_sao_paulo()?) } else { None };
    db::query!(
        "UPDATE divisao_conta SET recebido_em = {recebido_em} WHERE id = {id} \
         RETURNING id, conta_mensal_id, pessoa_id, valor_centavos, recebido_em, criado_em"
    )
    .update_returning_as::<DivisaoConta>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))
}

/// Divide a conta do mês em partes iguais (substitui a divisão atual). Com
/// `incluir_minha_parte`, rateia por (pessoas + 1) e a sua parte fica como resto.
pub async fn dividir_igual_conta(
    usuario_id: i64,
    conta_mensal_id: i64,
    pessoa_ids: &[i64],
    incluir_minha_parte: bool,
) -> laravel::Result<Vec<DivisaoDaConta>> {
    if pessoa_ids.is_empty() {
        return Err(laravel::abort_with(400, "Informe ao menos uma pessoa"));
    }

    db::transaction(async |_tx| {
        let conta = travar_conta_mensal(conta_mensal_id).await?;
        for &pid in pessoa_ids {
            if db::query!("SELECT id FROM pessoa WHERE id = {pid} AND user_id = {usuario_id}")
                .scalar::<i64>()
                .await?
                .is_none()
            {
                return Err(laravel::abort_with(404, format!("Pessoa {pid} não encontrada")));
            }
        }

        let partes = if incluir_minha_parte { pessoa_ids.len() + 1 } else { pessoa_ids.len() };
        let valores = ratear(conta.valor_centavos, partes as i64);
        let valores_pessoas = if incluir_minha_parte { &valores[1..] } else { &valores[..] };

        db::query!("DELETE FROM divisao_conta WHERE conta_mensal_id = {conta_mensal_id}")
            .delete()
            .await?;
        for (&pessoa_id, &valor) in pessoa_ids.iter().zip(valores_pessoas) {
            db::query!(
                "INSERT INTO divisao_conta (conta_mensal_id, pessoa_id, valor_centavos) \
                 VALUES ({conta_mensal_id}, {pessoa_id}, {valor})"
            )
            .insert()
            .await?;
        }

        propagar_adiante(conta_mensal_id).await?;
        divisoes_da_conta(conta_mensal_id).await
    })
    .await
}

/// A receber de contas por pessoa (em aberto), até o **mês seguinte** ao atual.
/// Left join preserva pessoas sem nenhuma divisão (total 0).
pub async fn totais_por_pessoa_contas(
    usuario_id: i64,
    mes_atual: &str,
) -> laravel::Result<Vec<TotalPorPessoaConta>> {
    let limite = mes_seguinte(mes_atual);
    db::query!(
        "SELECT p.id AS pessoa_id, p.nome AS pessoa, \
                coalesce(sum(CASE WHEN dc.recebido_em IS NULL AND cm.mes_referencia <= {limite} \
                    THEN dc.valor_centavos ELSE 0 END), 0)::bigint AS a_receber_centavos \
         FROM pessoa p \
         LEFT JOIN divisao_conta dc ON dc.pessoa_id = p.id \
         LEFT JOIN conta_mensal cm ON cm.id = dc.conta_mensal_id \
         WHERE p.user_id = {usuario_id} \
         GROUP BY p.id, p.nome \
         ORDER BY p.nome ASC"
    )
    .select_as::<TotalPorPessoaConta>()
    .await
}
// `lancamentos_conta_da_pessoa` foi dissolvida no SELECT com UNION ALL de
// `relatorio_pessoa.rs` (ordenação pt-BR no banco); os filtros vivem lá agora.
