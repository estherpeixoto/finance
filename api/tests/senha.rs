//! Esqueci / redefinir senha (Fase A2). O e-mail é fakeado; o token sai do link do
//! e-mail enviado. O link sempre aponta para o front (`FRONT_URL`), nunca para o `Host`.

use app::mail::RedefinirSenhaEmail;
use app::models::User;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Extrai o `token` (cru) do link `..?token=<enc>&email=<enc>`, desfazendo o percent-encode.
fn token_do_link(url: &str) -> String {
    let query = url.split('?').nth(1).expect("link tem query string");
    let bruto = query
        .split('&')
        .find_map(|kv| kv.strip_prefix("token="))
        .expect("link tem token");
    percent_decode(bruto)
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%' && i + 2 < bytes.len())
            .then(|| u8::from_str_radix(&s[i + 1..i + 3], 16).ok())
            .flatten();
        match hex {
            Some(b) => {
                out.push(b);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(out).expect("utf-8 válido")
}

async fn usuario(email: &str) -> laravel::Result<User> {
    // E-mail com `+` exercita o percent-encode do link.
    create!(User { name: "Fulana", email: email, password: "senha-antiga" }).await
}

/// Quem tinha senha provisória e redefine por e-mail sai da obrigação de trocar.
#[laravel::test]
async fn redefinir_encerra_a_senha_provisoria(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Esther",
        email: "prov@exemplo.com",
        password: "admin",
        must_change_password: true,
    })
    .await?;
    let mail = mail::fake();

    app.post("/api/esqueci-senha").json(json!({ "email": user.email })).await.assert_ok();
    let token = token_do_link(&mail.sent::<RedefinirSenhaEmail>()[0].mailable().url);

    app.post("/api/redefinir-senha")
        .json(json!({
            "token": token,
            "email": user.email,
            "password": "senha-nova-123",
            "password_confirmation": "senha-nova-123",
        }))
        .await
        .assert_ok();

    // Login relê do banco: a flag foi zerada junto com a redefinição.
    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-nova-123" }))
        .await
        .assert_ok()
        .assert_json_path("trocarSenha", false);
    Ok(())
}

#[laravel::test]
async fn fluxo_de_redefinicao_troca_a_senha(app: Application) -> laravel::Result<()> {
    let user = usuario("ana+teste@exemplo.com").await?;
    let mail = mail::fake();

    app.post("/api/esqueci-senha")
        .json(json!({ "email": user.email }))
        .await
        .assert_ok();

    mail.assert_sent_to::<RedefinirSenhaEmail>(&user);
    let enviados = mail.sent::<RedefinirSenhaEmail>();
    let url = enviados[0].mailable().url.clone();
    assert!(
        url.starts_with("http://localhost:3000/redefinir-senha?token="),
        "o link deve apontar para o FRONT_URL: {url}"
    );
    let token = token_do_link(&url);

    app.post("/api/redefinir-senha")
        .json(json!({
            "token": token,
            "email": user.email,
            "password": "senha-nova-123",
            "password_confirmation": "senha-nova-123",
        }))
        .await
        .assert_ok();

    // A senha nova entra; a antiga não.
    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-nova-123" }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-antiga" }))
        .await
        .assert_status(422)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn token_e_de_uso_unico(app: Application) -> laravel::Result<()> {
    let user = usuario("bia+teste@exemplo.com").await?;
    let mail = mail::fake();

    app.post("/api/esqueci-senha").json(json!({ "email": user.email })).await.assert_ok();
    let token = token_do_link(&mail.sent::<RedefinirSenhaEmail>()[0].mailable().url);

    let corpo = json!({
        "token": token,
        "email": user.email,
        "password": "outra-senha-123",
        "password_confirmation": "outra-senha-123",
    });

    app.post("/api/redefinir-senha").json(corpo.clone()).await.assert_ok();
    // Reusar o mesmo token falha (422 no campo email).
    app.post("/api/redefinir-senha").json(corpo).await.assert_status(422);
    Ok(())
}

/// E-mail que não existe: mesma resposta (200) e nada é enviado — não revela a conta.
#[laravel::test]
async fn email_desconhecido_responde_igual_e_nao_envia(app: Application) {
    let mail = mail::fake();

    app.post("/api/esqueci-senha")
        .json(json!({ "email": "ninguem@exemplo.com" }))
        .await
        .assert_ok();

    mail.assert_nothing_sent();
}

/// O link vem do `FRONT_URL`, não do `Host` da requisição (que seria envenenável).
#[laravel::test]
async fn link_ignora_host_forjado(app: Application) -> laravel::Result<()> {
    let user = usuario("ced@exemplo.com").await?;
    let mail = mail::fake();

    app.post("/api/esqueci-senha")
        .header("host", "evil.example.com")
        .json(json!({ "email": user.email }))
        .await
        .assert_ok();

    let url = mail.sent::<RedefinirSenhaEmail>()[0].mailable().url.clone();
    assert!(url.starts_with("http://localhost:3000/"), "ignorou o FRONT_URL: {url}");
    assert!(!url.contains("evil.example.com"), "vazou o Host forjado: {url}");
    Ok(())
}

#[laravel::test]
async fn confirmacao_divergente_responde_422(app: Application) -> laravel::Result<()> {
    let user = usuario("dani@exemplo.com").await?;
    let mail = mail::fake();

    app.post("/api/esqueci-senha").json(json!({ "email": user.email })).await.assert_ok();
    let token = token_do_link(&mail.sent::<RedefinirSenhaEmail>()[0].mailable().url);

    app.post("/api/redefinir-senha")
        .json(json!({
            "token": token,
            "email": user.email,
            "password": "senha-nova-123",
            "password_confirmation": "nao-bate-123",
        }))
        .await
        .assert_status(422);
    Ok(())
}

/// Redefinir derruba as sessões antigas: um cookie de antes da troca vira guest.
#[laravel::test]
async fn redefinir_derruba_sessoes_antigas(app: Application) -> laravel::Result<()> {
    let user = usuario("edu@exemplo.com").await?;

    let login = app
        .post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-antiga" }))
        .await;
    login.assert_ok();

    let mail = mail::fake();
    app.post("/api/esqueci-senha").json(json!({ "email": user.email })).await.assert_ok();
    let token = token_do_link(&mail.sent::<RedefinirSenhaEmail>()[0].mailable().url);

    app.post("/api/redefinir-senha")
        .json(json!({
            "token": token,
            "email": user.email,
            "password": "senha-nova-123",
            "password_confirmation": "senha-nova-123",
        }))
        .await
        .assert_ok();

    app.get("/api/me").with_cookies_from(&login).await.assert_status(401);
    Ok(())
}
