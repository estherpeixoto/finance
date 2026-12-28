//! Autenticação por sessão (login/logout/me). O front (Nuxt SPA) consome via proxy
//! same-origin, então os handlers devolvem JSON, não `Redirect`. O grupo `api` recebe
//! `EncryptCookies` + `StartSession` em `app.rs` para a sessão funcionar aqui.

use laravel::auth::{Auth, Authenticated, Passwords};
use laravel::config::Section;
use laravel::hash::Password;
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::services::Front;
use crate::mail::RedefinirSenhaEmail;
use crate::models::User;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsuarioInfo {
    pub id: i64,
    pub nome: String,
    pub email: String,
}

impl From<&User> for UsuarioInfo {
    fn from(user: &User) -> Self {
        UsuarioInfo { id: user.id as i64, nome: user.name.clone(), email: user.email.clone() }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// Entra com e-mail e senha. Limita a 5 tentativas/min por e-mail+rede. Devolve o
/// usuário em JSON; credenciais erradas → 422 (mensagem no campo `email`).
pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Json<UsuarioInfo>> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::Error::msg("sem usuário após login"))?;
    Ok(Json((&user).into()))
}

/// Encerra a sessão do aparelho atual (mantém o "lembrar" dos outros aparelhos).
pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout_current_device().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Usuário logado (o front usa para o guard). Guest → 401 automático.
pub async fn me(user: Authenticated<User>) -> Json<UsuarioInfo> {
    Json((&*user).into())
}

#[laravel::input]
#[validate(anyone)]
pub struct EsqueciSenha {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

/// Dispara o e-mail com o link de redefinição. Resposta idêntica exista ou não o e-mail
/// (não revela se a conta existe — o `send_reset_link_with` só chama o closure quando há
/// usuário). O link aponta para o front (`FRONT_URL`), nunca para o `Host`. Envia em
/// background: a resposta não espera o provedor e não exige worker de fila.
pub async fn esqueci_senha(
    passwords: Passwords<User>,
    front: Section<Front>,
    form: Valid<EsqueciSenha>,
) -> laravel::Result<Json<Value>> {
    let base = front.url.trim_end_matches('/').to_owned();
    // O token é atrelado a este e-mail (o mesmo passado ao `send_reset_link_with`), então
    // é ele que vai no link — não o `user.email`.
    let destino = form.email.clone();
    passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = format!(
                "{base}/redefinir-senha?token={}&email={}",
                encode_componente(&token),
                encode_componente(&destino),
            );
            mail::to(&user).send_background(RedefinirSenhaEmail {
                nome: user.name.clone(),
                url,
                minutos: 60,
            })?;
            Ok(())
        })
        .await?;

    Ok(Json(json!({ "ok": true })))
}

#[laravel::input]
#[validate(anyone)]
pub struct RedefinirSenha {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Redefine a senha a partir do token (uso único, 60 min). Token inválido/expirado →
/// 422 no campo `email`; senha fraca/não confirmada → 422 no campo `password`. Derruba
/// as outras sessões do usuário.
pub async fn redefinir_senha(
    passwords: Passwords<User>,
    form: Valid<RedefinirSenha>,
) -> laravel::Result<Json<Value>> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Percent-encode de um componente de URL (RFC 3986): mantém só os não-reservados
/// (`A-Z a-z 0-9 - . _ ~`) e escapa o resto. Evita depender de crate nova.
fn encode_componente(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
