use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cartao", |table| {
            table.id();
            table.string("nome");
            table.string("cor");
            table.integer("limite_centavos");
            table.integer("dia_fechamento");
            table.integer("dia_vencimento");
            table
                .string("criado_em")
                .default(db::raw!("to_char((now() at time zone 'utc'), 'YYYY-MM-DD HH24:MI:SS')"));
        })
        .await
}
