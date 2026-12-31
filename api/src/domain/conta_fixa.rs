//! Contas fixas da casa (espelha `server/utils/contaFixa.ts`).
//!
//! `conta_fixa` é o template recorrente; `conta_mensal` é a ocorrência de um mês (o
//! papel da `parcela` na fatura). `contas_do_mes` lê/cria no banco (lazy, idempotente),
//! mesmo padrão de `fatura_aberta`. `status_conta_mensal` é puro.

use laravel::db;
use serde::Serialize;

use super::datas::ultimo_dia_do_mes;
use super::divisao_conta::copiar_divisao_para_novo_mes;
use super::registros::ContaMensal;


#[derive(db::FromRow)]
struct AtivaCf {
    id: i64,
    dia_vencimento: i64,
    valor_padrao_centavos: i64,
}

#[derive(db::FromRow)]
struct LinhaContaMes {
    id: i64,
    conta_fixa_id: i64,
    descricao: String,
    categoria: Option<String>,
    dia_vencimento: i64,
    mes_referencia: String,
    data_vencimento: String,
    valor_centavos: i64,
    paga_em: Option<String>,
    dividido_centavos: i64,
    a_receber_centavos: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContaDoMes {
    pub id: i64,
    pub conta_fixa_id: i64,
    pub descricao: String,
    pub categoria: Option<String>,
    pub dia_vencimento: i64,
    pub mes_referencia: String,
    pub data_vencimento: String,
    pub valor_centavos: i64,
    pub paga_em: Option<String>,
    pub status: &'static str,
    pub dividido_centavos: i64,
    pub a_receber_centavos: i64,
    pub sua_parte_centavos: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotaisDoMes {
    pub total_centavos: i64,
    pub pago_centavos: i64,
    pub falta_centavos: i64,
    pub a_receber_centavos: i64,
}

/// Status derivado (nunca gravado): `paga_em` manda; senão vencida/a vencer pela data.
pub fn status_conta_mensal(
    paga_em: &Option<String>,
    data_vencimento: &str,
    hoje: &str,
) -> &'static str {
    if paga_em.is_some() {
        return "paga";
    }
    // Comparação lexicográfica de YYYY-MM-DD = cronológica.
    if data_vencimento < hoje { "vencida" } else { "a vencer" }
}

/// Vencimento (`YYYY-MM-DD`) do dia dentro do mês de referência, com clamp ao último dia.
pub fn data_vencimento_no_mes(mes_ref: &str, dia: i64) -> String {
    let ano: i64 = mes_ref[0..4].parse().unwrap_or(0);
    let mes: i64 = mes_ref[5..7].parse().unwrap_or(1);
    let d = dia.min(ultimo_dia_do_mes(ano, mes));
    format!("{mes_ref}-{d:02}")
}

/// Insere a ocorrência; se já existir (único conta+mês), devolve a existente (nunca
/// sobrescreve). Mês novo herda a divisão do mês anterior, reescalada (carry-forward).
async fn criar_ou_obter_conta_mensal(
    conta_fixa_id: i64,
    mes_referencia: &str,
    valor_centavos: i64,
    data_vencimento: &str,
) -> laravel::Result<ContaMensal> {
    let inserida = db::query!(
        "INSERT INTO conta_mensal (conta_fixa_id, mes_referencia, valor_centavos, data_vencimento) \
         VALUES ({conta_fixa_id}, {mes_referencia}, {valor_centavos}, {data_vencimento}) \
         ON CONFLICT DO NOTHING RETURNING id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em"
    )
    .insert_returning_as::<ContaMensal>()
    .await?;

    if let Some(nova) = inserida {
        copiar_divisao_para_novo_mes(&nova).await?;
        return Ok(nova);
    }

    db::query!(
        "SELECT id, conta_fixa_id, mes_referencia, valor_centavos, data_vencimento, paga_em FROM conta_mensal \
         WHERE conta_fixa_id = {conta_fixa_id} AND mes_referencia = {mes_referencia}"
    )
    .select_one_as::<ContaMensal>()
    .await?
    .ok_or_else(|| laravel::Error::msg("conta_mensal não encontrada após conflito"))
}

/// Contas de um mês: materializa (find-or-create) a ocorrência de cada conta ativa
/// (só no mês atual e futuros), depois lê tudo com status/divisão. Ordenado por vencimento.
pub async fn contas_do_mes(
    usuario_id: i64,
    mes_ref: &str,
    hoje: &str,
) -> laravel::Result<Vec<ContaDoMes>> {
    if mes_ref >= &hoje[0..7] {
        let ativas =
            db::query!("SELECT id, dia_vencimento, valor_padrao_centavos FROM conta_fixa \
                        WHERE arquivada_em IS NULL AND user_id = {usuario_id}")
                .select_as::<AtivaCf>()
                .await?;

        db::transaction(async |_tx| {
            for cf in &ativas {
                let venc = data_vencimento_no_mes(mes_ref, cf.dia_vencimento);
                criar_ou_obter_conta_mensal(cf.id, mes_ref, cf.valor_padrao_centavos, &venc).await?;
            }
            Ok::<(), laravel::Error>(())
        })
        .await?;
    }

    let linhas = db::query!(
        "SELECT cm.id, cf.id AS conta_fixa_id, cf.descricao, cat.nome AS categoria, \
                cf.dia_vencimento, cm.mes_referencia, cm.data_vencimento, cm.valor_centavos, \
                cm.paga_em, \
                coalesce(sum(dc.valor_centavos), 0)::bigint AS dividido_centavos, \
                coalesce(sum(CASE WHEN dc.recebido_em IS NULL THEN dc.valor_centavos ELSE 0 END), 0)::bigint \
                    AS a_receber_centavos \
         FROM conta_mensal cm \
         INNER JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id \
         LEFT JOIN categoria cat ON cat.id = cf.categoria_id \
         LEFT JOIN divisao_conta dc ON dc.conta_mensal_id = cm.id \
         WHERE cm.mes_referencia = {mes_ref} AND cf.user_id = {usuario_id} \
         GROUP BY cm.id, cf.id, cat.id \
         ORDER BY cm.data_vencimento ASC, cf.descricao COLLATE \"C\" ASC"
    )
    .select_as::<LinhaContaMes>()
    .await?;

    Ok(linhas
        .into_iter()
        .map(|l| ContaDoMes {
            status: status_conta_mensal(&l.paga_em, &l.data_vencimento, hoje),
            sua_parte_centavos: l.valor_centavos - l.dividido_centavos,
            id: l.id,
            conta_fixa_id: l.conta_fixa_id,
            descricao: l.descricao,
            categoria: l.categoria,
            dia_vencimento: l.dia_vencimento,
            mes_referencia: l.mes_referencia,
            data_vencimento: l.data_vencimento,
            valor_centavos: l.valor_centavos,
            paga_em: l.paga_em,
            dividido_centavos: l.dividido_centavos,
            a_receber_centavos: l.a_receber_centavos,
        })
        .collect())
}

/// Totais do mês: soma, pago (só com `paga_em`), o que falta e o a receber de terceiros.
pub fn totais_do_mes(contas: &[ContaDoMes]) -> TotaisDoMes {
    let total_centavos = contas.iter().map(|c| c.valor_centavos).sum();
    let pago_centavos =
        contas.iter().filter(|c| c.paga_em.is_some()).map(|c| c.valor_centavos).sum::<i64>();
    let a_receber_centavos = contas.iter().map(|c| c.a_receber_centavos).sum();
    TotaisDoMes {
        total_centavos,
        pago_centavos,
        falta_centavos: total_centavos - pago_centavos,
        a_receber_centavos,
    }
}
