//! Registros de linha do banco (espelham os tipos `$inferSelect` de `server/db/schema.ts`).
//!
//! `db::FromRow` mapeia o campo (snake_case) para a coluna de mesmo nome; `serde` com
//! `rename_all = "camelCase"` reproduz o contrato JSON camelCase do app atual. Campos
//! anuláveis são `Option<_>` e serializam como `null` (presentes), como no Drizzle.

use laravel::db;
use serde::Serialize;

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cartao {
    pub id: i64,
    pub nome: String,
    pub cor: String,
    pub limite_centavos: i64,
    pub dia_fechamento: i64,
    pub dia_vencimento: i64,
    pub criado_em: String,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fatura {
    pub id: i64,
    pub cartao_id: i64,
    pub mes_referencia: String,
    pub data_fechamento: String,
    pub data_vencimento: String,
    pub paga_em: Option<String>,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Categoria {
    pub id: i64,
    pub nome: String,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pessoa {
    pub id: i64,
    pub nome: String,
    pub criado_em: String,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compra {
    pub id: i64,
    pub cartao_id: i64,
    pub descricao: String,
    pub categoria_id: i64,
    pub valor_total_centavos: i64,
    pub num_parcelas: i64,
    pub data_compra: Option<String>,
    pub criado_em: String,
    pub arquivada_em: Option<String>,
    pub origem: Option<String>,
    pub titulo_original: Option<String>,
    pub importacao_chave: Option<String>,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcela {
    pub id: i64,
    pub compra_id: i64,
    pub fatura_id: i64,
    pub numero: i64,
    pub valor_centavos: i64,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Divisao {
    pub id: i64,
    pub parcela_id: i64,
    pub pessoa_id: i64,
    pub valor_centavos: i64,
    pub recebido_em: Option<String>,
    pub criado_em: String,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContaFixa {
    pub id: i64,
    pub descricao: String,
    pub valor_padrao_centavos: i64,
    pub dia_vencimento: i64,
    pub categoria_id: Option<i64>,
    pub arquivada_em: Option<String>,
    pub criado_em: String,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContaMensal {
    pub id: i64,
    pub conta_fixa_id: i64,
    pub mes_referencia: String,
    pub valor_centavos: i64,
    pub data_vencimento: String,
    pub paga_em: Option<String>,
}

#[derive(Debug, Clone, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DivisaoConta {
    pub id: i64,
    pub conta_mensal_id: i64,
    pub pessoa_id: i64,
    pub valor_centavos: i64,
    pub recebido_em: Option<String>,
    pub criado_em: String,
}
