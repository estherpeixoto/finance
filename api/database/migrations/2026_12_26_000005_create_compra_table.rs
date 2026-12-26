use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("compra", |table| {
            table.id();
            table.foreign_id("cartao_id").references("cartao");
            table.text("descricao");
            table.foreign_id("categoria_id").references("categoria");
            table.integer("valor_total_centavos");
            table.integer("num_parcelas");
            table.string("data_compra").nullable();
            table
                .string("criado_em")
                .default(db::raw!("to_char((now() at time zone 'utc'), 'YYYY-MM-DD HH24:MI:SS')"));
            table.string("origem").nullable();
            table.text("titulo_original").nullable();
            table.text("importacao_chave").nullable().unique();
            table.string("arquivada_em").nullable();
        })
        .await
}
