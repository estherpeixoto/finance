use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("parcela", |table| {
            table.id();
            table.foreign_id("compra_id").references("compra").cascade_on_delete();
            table.foreign_id("fatura_id").references("fatura");
            table.integer("numero");
            table.integer("valor_centavos");
        })
        .await
}
