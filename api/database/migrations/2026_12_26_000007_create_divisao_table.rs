use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("divisao", |table| {
            table.id();
            table.foreign_id("parcela_id").references("parcela").cascade_on_delete();
            table.foreign_id("pessoa_id").references("pessoa");
            table.integer("valor_centavos");
            table.string("recebido_em").nullable();
            table
                .string("criado_em")
                .default(db::raw!("to_char((now() at time zone 'utc'), 'YYYY-MM-DD HH24:MI:SS')"));

            table.unique(["parcela_id", "pessoa_id"]).name("divisao_parcela_pessoa_unico");
        })
        .await
}
