use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// URL base do front (Nuxt). O link de redefinição de senha aponta para cá, **nunca**
/// para o Host da requisição (que o `trust_hosts` permissivo deixaria envenenar). Tem
/// default para não travar testes/CI, que não setam `FRONT_URL`.
#[derive(Debug, Clone, Section)]
pub struct Front {
    #[env("FRONT_URL", default = "http://localhost:3000")]
    pub url: String,
}

/// Usuário inicial semeado em `local`/`testing` (ver `database/seeders`). E-mail e nome
/// ficam **fora do código-fonte** (o repo é público): defina `SEED_ADMIN_EMAIL`/
/// `SEED_ADMIN_NOME` no seu `.env` local. Os defaults são placeholders genéricos, só pra
/// o seed não quebrar sem as variáveis. Em produção o seeder não cria conta (nasce por
/// `usuario:criar`), então isto nunca é lido lá.
#[derive(Debug, Clone, Section)]
pub struct SeedAdmin {
    #[env("SEED_ADMIN_EMAIL", default = "admin@example.com")]
    pub email: String,
    #[env("SEED_ADMIN_NOME", default = "Admin")]
    pub nome: String,
}
