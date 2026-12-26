use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("divisao_conta", |table| {
            table.id();
            table.foreign_id("conta_mensal_id").references("conta_mensal").cascade_on_delete();
            table.foreign_id("pessoa_id").references("pessoa");
            table.integer("valor_centavos");
            table.string("recebido_em").nullable();
            table
                .string("criado_em")
                .default(db::raw!("to_char((now() at time zone 'utc'), 'YYYY-MM-DD HH24:MI:SS')"));

            table.unique(["conta_mensal_id", "pessoa_id"]).name("divisao_conta_conta_pessoa_unico");
        })
        .await
}
