//! "Quanto eu devo, líquido" (espelha `server/utils/meuResumo.ts`).
//!
//! líquido = (faturas em aberto + contas em aberto) − (a receber de todos).
//! Faturas: parcelas de compras não arquivadas em faturas não pagas (todos os meses).
//! Contas: ocorrências não pagas até o mês seguinte ao atual. A receber: divisões em
//! aberto (mesmo total do topo da tela), inclusive de faturas/contas já pagas.

use laravel::db;
use serde::Serialize;

use super::datas::mes_seguinte;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeuResumo {
    pub devo_centavos: i64,
    pub a_receber_centavos: i64,
    pub liquido_centavos: i64,
}

pub async fn meu_resumo(mes_atual: &str) -> laravel::Result<MeuResumo> {
    let limite = mes_seguinte(mes_atual);

    let devo_faturas = db::query!(
        "SELECT coalesce(sum(pa.valor_centavos), 0)::bigint \
         FROM parcela pa \
         INNER JOIN fatura f ON f.id = pa.fatura_id \
         INNER JOIN compra c ON c.id = pa.compra_id \
         WHERE f.paga_em IS NULL AND c.arquivada_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let devo_contas = db::query!(
        "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM conta_mensal \
         WHERE paga_em IS NULL AND mes_referencia <= {limite}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let a_receber_faturas = db::query!(
        "SELECT coalesce(sum(d.valor_centavos), 0)::bigint \
         FROM divisao d \
         INNER JOIN parcela pa ON pa.id = d.parcela_id \
         INNER JOIN compra c ON c.id = pa.compra_id \
         WHERE d.recebido_em IS NULL AND c.arquivada_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let a_receber_contas = db::query!(
        "SELECT coalesce(sum(dc.valor_centavos), 0)::bigint \
         FROM divisao_conta dc \
         INNER JOIN conta_mensal cm ON cm.id = dc.conta_mensal_id \
         WHERE dc.recebido_em IS NULL AND cm.mes_referencia <= {limite}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let devo = devo_faturas + devo_contas;
    let a_receber = a_receber_faturas + a_receber_contas;
    Ok(MeuResumo {
        devo_centavos: devo,
        a_receber_centavos: a_receber,
        liquido_centavos: devo - a_receber,
    })
}
