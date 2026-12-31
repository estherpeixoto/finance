//! Papel de admin e desativação de contas. `is_admin` marca quem pode usar a rotina restrita
//! de cadastro de usuários (`/api/usuarios`); entra com default `false`, então ninguém vira
//! admin sozinho — a conta inicial é promovida por `usuario:admin`. `disabled_at` desativa uma
//! conta sem apagá-la (as FKs `user_id` não têm cascade, um delete falharia p/ quem tem dados):
//! nulo = ativa; preenchido = o login recusa e as rotas respondem 401.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_admin").default(false);
            table.timestamp("disabled_at").nullable();
        })
        .await
}
