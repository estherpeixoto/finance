use laravel::foundation::ApplicationBuilder;
use laravel::cookie::EncryptCookies;
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // API interna (ClusterIP, sem ingress, sem URLs absolutas): o proxy do front é o
            // único cliente e, atrás do Traefik, o Host/X-Forwarded-Host varia — confiar em
            // todos evita o 400 do TrustHosts sem depender de APP_URL nem do TrustProxies...
            middleware.trust_hosts(["*"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
            // O front (Nuxt SPA) fala com /api por cookie de sessão same-origin. O grupo
            // `api` é stateless por padrão, então ligamos sessão + CSRF aqui, na ordem do
            // grupo `web`: cookies → sessão → proteção CSRF.
            middleware.api(|api| {
                api.append(EncryptCookies::default())
                    .append(StartSession)
                    .append(PreventRequestForgery::default());
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
