//! Importação de lançamentos de uma fatura para o modelo do app
//! (espelha `server/utils/importacao.ts`).
//!
//! Cada linha do extrato vira um `compra` + uma `parcela` na fatura do vencimento.
//! A deduplicação usa a chave `origem|titulo_original|valor|data` (índice único em
//! `compra.importacao_chave`): reimportar o mesmo extrato não duplica.

use laravel::db;
use serde::Serialize;

use super::fatura::obter_fatura_do_vencimento;
use super::importador::LinhaImportada;

pub struct DadosImportacao {
    pub cartao_id: i64,
    pub vencimento: String,
    pub origem: String,
    pub linhas: Vec<LinhaImportada>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoImportacao {
    pub importados: i64,
    pub duplicados: i64,
}

const CATEGORIA_PADRAO: &str = "Outros";

/// Garante a categoria padrão dos itens importados e devolve seu id.
async fn categoria_padrao() -> laravel::Result<i64> {
    db::query!("INSERT INTO categoria (nome) VALUES ({CATEGORIA_PADRAO}) ON CONFLICT DO NOTHING")
        .insert()
        .await?;
    db::query!("SELECT id FROM categoria WHERE nome = {CATEGORIA_PADRAO}")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg("categoria padrão não encontrada após upsert"))
}

fn chave_importacao(origem: &str, l: &LinhaImportada) -> String {
    format!("{}|{}|{}|{}", origem, l.titulo_original, l.valor_centavos, l.data_compra)
}

/// Importa as linhas na fatura do vencimento. Idempotente. Em transação.
pub async fn importar_lancamentos(dados: DadosImportacao) -> laravel::Result<ResultadoImportacao> {
    db::transaction(async |_tx| {
        let fatura = obter_fatura_do_vencimento(dados.cartao_id, &dados.vencimento).await?;
        let categoria_id = categoria_padrao().await?;

        let mut importados = 0;
        let mut duplicados = 0;

        for l in &dados.linhas {
            let chave = chave_importacao(&dados.origem, l);
            let (cartao_id, origem) = (dados.cartao_id, &dados.origem);
            let compra_id = db::query!(
                "INSERT INTO compra \
                    (cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, \
                     data_compra, origem, titulo_original, importacao_chave) \
                 VALUES ({cartao_id}, {l.titulo_base}, {categoria_id}, {l.valor_centavos}, \
                         {l.parcela_total}, {l.data_compra}, {origem}, {l.titulo_original}, {chave}) \
                 ON CONFLICT (cartao_id, importacao_chave) DO NOTHING RETURNING id"
            )
            .scalar::<i64>()
            .await?;

            let Some(compra_id) = compra_id else {
                duplicados += 1; // já importado antes (mesma chave)
                continue;
            };

            let (fatura_id, numero, valor) = (fatura.id, l.parcela_atual, l.valor_centavos);
            db::query!(
                "INSERT INTO parcela (compra_id, fatura_id, numero, valor_centavos) \
                 VALUES ({compra_id}, {fatura_id}, {numero}, {valor})"
            )
            .insert()
            .await?;
            importados += 1;
        }

        Ok(ResultadoImportacao { importados, duplicados })
    })
    .await
}
