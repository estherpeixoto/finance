use laravel::db;
use laravel::db::seeder;
use laravel::model::create;

use crate::config::services::SeedAdmin;
use crate::models::User;

/// Senha provisória do usuário inicial: no primeiro login o app obriga a trocá-la
/// (`must_change_password`). O e-mail e o nome vêm da config `SeedAdmin` (env
/// `SEED_ADMIN_EMAIL`/`SEED_ADMIN_NOME`), para não fixar dados pessoais no repo público.
const ADMIN_SENHA_PADRAO: &str = "admin";

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    categorias().await?;
    usuario_inicial().await?;
    Ok(())
}

/// Categorias fixas (espelha `server/db/seed.ts`). Idempotente: apoia-se no índice
/// único de `categoria.nome` + `ON CONFLICT DO NOTHING`, então rodar de novo não duplica.
async fn categorias() -> laravel::Result<()> {
    for nome in ["Alimentação", "Transporte", "Casa", "Lazer", "Saúde", "Outros"] {
        db::query!("INSERT INTO categoria (nome) VALUES ({nome}) ON CONFLICT DO NOTHING")
            .insert()
            .await?;
    }
    Ok(())
}

/// Usuário inicial com senha provisória. Só em `local`/`testing`: o initContainer de
/// produção roda `migrate --seed --force`, e semear uma senha conhecida lá deixaria a conta
/// aberta para quem logasse primeiro. Em produção a conta nasce por `usuario:criar`.
/// Idempotente via `first_or_create`: se o e-mail já existe, nada muda — reexecutar nunca
/// redefine a senha de quem já entrou.
async fn usuario_inicial() -> laravel::Result<()> {
    if !matches!(laravel::config().app.env.as_str(), "local" | "testing") {
        return Ok(());
    }

    let (email, nome) = {
        let config = laravel::config();
        let admin = config.section::<SeedAdmin>();
        (admin.email.clone(), admin.nome.clone())
    };
    User::first_or_create(
        User::email.eq(&email),
        create!(User {
            name: &nome,
            password: ADMIN_SENHA_PADRAO,
            must_change_password: true,
            is_admin: true,
            ..
        }),
    )
    .await?;
    Ok(())
}
