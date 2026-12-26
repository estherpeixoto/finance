//! Relatório do que uma pessoa deve (espelha `server/utils/relatorioPessoa.ts`).
//!
//! Junta as duas fontes de "a receber" — faturas de cartão (`divisao`) e contas da casa
//! (`divisao_conta`) — e agrupa por mês. Reusa as mesmas funções de lançamento das de
//! total, então `total_centavos` bate com o número da lista de pessoas. Só itens EM ABERTO.

use std::collections::BTreeMap;

use laravel::db;
use serde::Serialize;

use super::datas::mes_seguinte;
use super::registros::Pessoa;

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRelatorioPessoa {
    pub origem: String,
    pub descricao: String,
    pub cartao: Option<String>,
    pub mes_referencia: String,
    pub numero: Option<i64>,
    pub num_parcelas: Option<i64>,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrupoRelatorioPessoa {
    pub mes_referencia: String,
    pub itens: Vec<ItemRelatorioPessoa>,
    pub subtotal_centavos: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatorioPessoa {
    pub pessoa_id: i64,
    pub pessoa: String,
    pub total_centavos: i64,
    pub grupos: Vec<GrupoRelatorioPessoa>,
}

/// Monta o relatório de uma pessoa. Aborta 404 se a pessoa não existe.
pub async fn relatorio_da_pessoa(pessoa_id: i64, mes_atual: &str) -> laravel::Result<RelatorioPessoa> {
    let pessoa = db::query!("SELECT id, nome, criado_em FROM pessoa WHERE id = {pessoa_id}")
        .select_one_as::<Pessoa>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Pessoa não encontrada"))?;

    // União das duas fontes num só SELECT para ordenar por descrição no banco com a
    // collation pt-BR (ICU) — espelha o `localeCompare(…, 'pt-BR')` do TS, que ordena
    // ignorando caixa/acento (ex.: "Aluguel" antes de "ANTHROPIC"). Os WHERE abaixo
    // repetem, byte a byte, os filtros de `lancamentos_da_pessoa` (↔ `totais_por_pessoa`)
    // e `lancamentos_conta_da_pessoa` (↔ `totais_por_pessoa_contas`), p/ o total bater.
    let limite = mes_seguinte(mes_atual);
    let itens = db::query!(
        "SELECT origem, descricao, cartao, mes_referencia, numero, num_parcelas, valor_centavos \
         FROM ( \
            SELECT 'cartao'::text AS origem, c.descricao, car.nome AS cartao, f.mes_referencia, \
                   p.numero, c.num_parcelas, d.valor_centavos, 0 AS origem_rank, d.id AS ord \
            FROM divisao d \
            INNER JOIN parcela p ON p.id = d.parcela_id \
            INNER JOIN compra c ON c.id = p.compra_id \
            INNER JOIN fatura f ON f.id = p.fatura_id \
            INNER JOIN cartao car ON car.id = f.cartao_id \
            WHERE d.pessoa_id = {pessoa_id} AND d.recebido_em IS NULL AND c.arquivada_em IS NULL \
            UNION ALL \
            SELECT 'conta'::text AS origem, cf.descricao, NULL::text AS cartao, cm.mes_referencia, \
                   NULL::bigint AS numero, NULL::bigint AS num_parcelas, dc.valor_centavos, \
                   1 AS origem_rank, dc.id AS ord \
            FROM divisao_conta dc \
            INNER JOIN conta_mensal cm ON cm.id = dc.conta_mensal_id \
            INNER JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id \
            WHERE dc.pessoa_id = {pessoa_id} AND dc.recebido_em IS NULL \
                  AND cm.mes_referencia <= {limite} \
         ) itens \
         ORDER BY mes_referencia ASC, descricao COLLATE \"pt-BR-x-icu\" ASC, origem_rank ASC, ord ASC"
    )
    .select_as::<ItemRelatorioPessoa>()
    .await?;

    let total_centavos = itens.iter().map(|i| i.valor_centavos).sum();

    // A query já vem ordenada (mês ASC, depois descrição pt-BR); o BTreeMap preserva a
    // ordem dos meses e cada Vec preserva a ordem de inserção (a de dentro do mês).
    let mut por_mes: BTreeMap<String, Vec<ItemRelatorioPessoa>> = BTreeMap::new();
    for it in itens {
        por_mes.entry(it.mes_referencia.clone()).or_default().push(it);
    }

    let grupos = por_mes
        .into_iter()
        .map(|(mes_referencia, itens_mes)| {
            let subtotal_centavos = itens_mes.iter().map(|i| i.valor_centavos).sum();
            GrupoRelatorioPessoa { mes_referencia, itens: itens_mes, subtotal_centavos }
        })
        .collect();

    Ok(RelatorioPessoa { pessoa_id: pessoa.id, pessoa: pessoa.nome, total_centavos, grupos })
}
