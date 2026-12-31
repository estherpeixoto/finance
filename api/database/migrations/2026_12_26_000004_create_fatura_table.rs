use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fatura", |table| {
            table.id();
            table.foreign_id("cartao_id").references("cartao");
            table.string("mes_referencia");
            table.string("data_fechamento");
            table.string("data_vencimento");
            table.string("paga_em").nullable();

            table.unique(["cartao_id", "mes_referencia"]).name("fatura_cartao_mes_unico");
        })
        .await
}
