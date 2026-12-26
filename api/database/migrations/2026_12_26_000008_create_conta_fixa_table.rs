use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("conta_fixa", |table| {
            table.id();
            table.text("descricao").unique();
            table.integer("valor_padrao_centavos");
            table.integer("dia_vencimento");
            table.foreign_id("categoria_id").nullable().references("categoria");
            table.string("arquivada_em").nullable();
            table
                .string("criado_em")
                .default(db::raw!("to_char((now() at time zone 'utc'), 'YYYY-MM-DD HH24:MI:SS')"));
        })
        .await
}
