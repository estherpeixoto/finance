mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Barra o domínio enquanto a senha for provisória (`must_change_password`). Só entra
/// nas rotas de domínio; `/me`, `/senha` e `/logout` ficam de fora para o usuário
/// conseguir se orientar e trocar a senha. Responde 403 com `code: "senha_provisoria"`
/// para o front redirecionar à troca em vez de só estourar um erro genérico. Roda depois
/// do `Authenticate`, então o usuário sempre existe aqui.
#[middleware]
pub async fn exige_senha_definitiva(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.must_change_password
    {
        return Ok(Json(json!({
            "code": "senha_provisoria",
            "message": "Defina uma senha antes de continuar.",
        }))
        .with_status(StatusCode::FORBIDDEN));
    }

    Ok(next.run(request).await)
}

/// Barra a conta desativada (`disabled_at`) em todo o grupo protegido, inclusive `/me` e
/// `/senha` — não basta checar no login (o cookie "remember" abriria outra sessão). Responde
/// **401** para o guard do front mandar a pessoa ao `/login`, onde o login também recusa.
#[middleware]
pub async fn bloqueia_desativado(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.disabled_at.is_some()
    {
        return Ok(Json(json!({
            "code": "conta_desativada",
            "message": "Esta conta foi desativada.",
        }))
        .with_status(StatusCode::UNAUTHORIZED));
    }

    Ok(next.run(request).await)
}

/// Restringe a rotina de usuários a quem é admin. Roda depois do `Authenticate`, então só
/// falta checar o papel; não-admin → **403**.
#[middleware]
pub async fn exige_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let admin = auth.user().await?.is_some_and(|user| user.is_admin);
    if !admin {
        return Ok(Json(json!({
            "code": "nao_autorizado",
            "message": "Acesso restrito a administradores.",
        }))
        .with_status(StatusCode::FORBIDDEN));
    }

    Ok(next.run(request).await)
}
