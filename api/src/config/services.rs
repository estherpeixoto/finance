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
