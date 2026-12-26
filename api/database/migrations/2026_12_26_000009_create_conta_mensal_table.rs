use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("conta_mensal", |table| {
            table.id();
            table.foreign_id("conta_fixa_id").references("conta_fixa").cascade_on_delete();
            table.string("mes_referencia");
            table.integer("valor_centavos");
            table.string("data_vencimento");
            table.string("paga_em").nullable();

            table.unique(["conta_fixa_id", "mes_referencia"]).name("conta_mensal_conta_mes_unico");
        })
        .await
}
