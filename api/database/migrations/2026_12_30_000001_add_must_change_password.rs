//! Senha provisória: o usuário inicial (seeder) nasce com uma senha padrão e
//! `must_change_password = true`, e precisa definir uma senha própria no primeiro login
//! antes de usar o app. A coluna entra com default `false`, então todos os usuários já
//! existentes e os criados por `usuario:criar` seguem sem a obrigação.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("must_change_password").default(false);
        })
        .await
}
