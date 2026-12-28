//! Criação/edição de compras (espelha `server/utils/compra.ts`).
//!
//! Uma compra se divide em parcelas: divisão inteira e o resto vai na parcela 1.
//! A parcela 1 cai na fatura escolhida; as demais nas faturas seguintes do mesmo
//! cartão (criadas via `proxima_fatura`). Tudo em transação — dentro dela, as queries
//! sem `tx` participam da transação automaticamente.

use laravel::db;

use super::datas::hoje_em_sao_paulo;
use super::fatura::proxima_fatura;
use super::registros::{Compra, Fatura};
use super::validacao::DadosCompra;

// Lista completa de colunas da compra (o `db::query!` não interpola consts).
// id, cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas,
// data_compra, criado_em, arquivada_em, origem, titulo_original, importacao_chave

async fn carregar_fatura(fatura_id: i64) -> laravel::Result<Fatura> {
    db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE id = {fatura_id}"
    )
    .select_one_as::<Fatura>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Fatura {fatura_id} não encontrada")))
}

/// Cria as parcelas de uma compra, distribuindo-as pelas faturas seguintes.
async fn inserir_parcelas(
    compra_id: i64,
    valor_total_centavos: i64,
    num_parcelas: i64,
    fatura_inicial: Fatura,
) -> laravel::Result<()> {
    let base = valor_total_centavos / num_parcelas;
    let resto = valor_total_centavos - base * num_parcelas;

    let mut fatura_atual = fatura_inicial;
    for numero in 1..=num_parcelas {
        if numero > 1 {
            fatura_atual = proxima_fatura(&fatura_atual).await?;
        }
        let fatura_id = fatura_atual.id;
        let valor = if numero == 1 { base + resto } else { base };
        db::query!(
            "INSERT INTO parcela (compra_id, fatura_id, numero, valor_centavos) \
             VALUES ({compra_id}, {fatura_id}, {numero}, {valor})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

/// Cria uma compra e suas parcelas, em transação. Deriva o cartão da fatura.
pub async fn criar_compra(dados: &DadosCompra) -> laravel::Result<Compra> {
    db::transaction(async |_tx| {
        let fatura_inicial = carregar_fatura(dados.fatura_id).await?;
        let compra = db::query!(
            "INSERT INTO compra \
                (cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, data_compra) \
             VALUES ({fatura_inicial.cartao_id}, {dados.descricao}, {dados.categoria_id}, \
                     {dados.valor_total_centavos}, {dados.num_parcelas}, {dados.data_compra}) \
             RETURNING id, cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, \
                       data_compra, criado_em, arquivada_em, origem, titulo_original, importacao_chave"
        )
        .insert_returning_as::<Compra>()
        .await?
        .ok_or_else(|| laravel::Error::msg("insert de compra não retornou linha"))?;

        inserir_parcelas(compra.id, dados.valor_total_centavos, dados.num_parcelas, fatura_inicial)
            .await?;
        Ok(compra)
    })
    .await
}

/// Edita uma compra: atualiza os campos e recria as parcelas. Em transação.
pub async fn editar_compra(id: i64, dados: &DadosCompra) -> laravel::Result<Compra> {
    db::transaction(async |_tx| {
        let existe = db::query!("SELECT id FROM compra WHERE id = {id}")
            .scalar::<i64>()
            .await?
            .is_some();
        if !existe {
            return Err(laravel::abort_with(404, format!("Compra {id} não encontrada")));
        }

        let fatura_inicial = carregar_fatura(dados.fatura_id).await?;

        db::query!("DELETE FROM parcela WHERE compra_id = {id}").delete().await?;

        let atualizada = db::query!(
            "UPDATE compra SET cartao_id = {fatura_inicial.cartao_id}, descricao = {dados.descricao}, \
                    categoria_id = {dados.categoria_id}, \
                    valor_total_centavos = {dados.valor_total_centavos}, \
                    num_parcelas = {dados.num_parcelas}, data_compra = {dados.data_compra} \
             WHERE id = {id} \
             RETURNING id, cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, \
                       data_compra, criado_em, arquivada_em, origem, titulo_original, importacao_chave"
        )
        .update_returning_as::<Compra>()
        .await?
        .ok_or_else(|| laravel::Error::msg("update de compra não retornou linha"))?;

        inserir_parcelas(id, dados.valor_total_centavos, dados.num_parcelas, fatura_inicial).await?;
        Ok(atualizada)
    })
    .await
}

/// Arquiva (soft delete) ou desarquiva uma compra. `arquivar=true` grava hoje (SP); `false`, null.
pub async fn arquivar_compra(id: i64, arquivar: bool) -> laravel::Result<Compra> {
    let arquivada_em = if arquivar { Some(hoje_em_sao_paulo()?) } else { None };
    db::query!(
        "UPDATE compra SET arquivada_em = {arquivada_em} WHERE id = {id} \
         RETURNING id, cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, \
                   data_compra, criado_em, arquivada_em, origem, titulo_original, importacao_chave"
    )
    .update_returning_as::<Compra>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Compra {id} não encontrada")))
}

/// Atualiza só o nome fantasia (descricao) de um lançamento, sem recriar parcelas.
pub async fn renomear_compra(id: i64, descricao: &str) -> laravel::Result<Compra> {
    db::query!(
        "UPDATE compra SET descricao = {descricao} WHERE id = {id} \
         RETURNING id, cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas, \
                   data_compra, criado_em, arquivada_em, origem, titulo_original, importacao_chave"
    )
    .update_returning_as::<Compra>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, "Lançamento não encontrado"))
}
