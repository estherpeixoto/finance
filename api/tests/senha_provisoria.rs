//! Senha provisória (primeiro login). O usuário inicial nasce com `must_change_password`;
//! o domínio fica bloqueado (403) até ele definir uma senha própria em `/api/senha`.

use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Usuário com senha provisória "admin", como o seeder cria.
async fn provisoria(email: &str) -> laravel::Result<User> {
    create!(User { name: "Esther", email: email, password: "admin", must_change_password: true })
        .await
}

#[laravel::test]
async fn login_com_senha_provisoria_entra_e_sinaliza_troca(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "admin" }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_json_path("trocarSenha", true);
    Ok(())
}

#[laravel::test]
async fn dominio_bloqueado_enquanto_a_senha_for_provisoria(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    app.get("/api/cartoes")
        .acting_as(&user)
        .await
        .assert_status(403)
        .assert_json_path("code", "senha_provisoria");
    Ok(())
}

/// Mesmo com a senha provisória, o usuário consegue se ver e sair.
#[laravel::test]
async fn me_e_logout_seguem_liberados(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    app.get("/api/me").acting_as(&user).await.assert_ok().assert_json_path("trocarSenha", true);
    app.post("/api/logout").acting_as(&user).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn senha_fraca_responde_422(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    app.put("/api/senha")
        .acting_as(&user)
        .json(json!({ "password": "123", "password_confirmation": "123" }))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn confirmacao_divergente_responde_422(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    app.put("/api/senha")
        .acting_as(&user)
        .json(json!({ "password": "senha-nova-123", "password_confirmation": "nao-bate-123" }))
        .await
        .assert_status(422);
    Ok(())
}

/// Depois de trocar a senha na mesma sessão: o domínio libera, a flag some e a senha
/// provisória não loga mais.
#[laravel::test]
async fn trocar_libera_o_dominio_e_encerra_a_provisoria(app: Application) -> laravel::Result<()> {
    let user = provisoria("admin@exemplo.com").await?;

    let login = app
        .post("/api/login")
        .json(json!({ "email": user.email, "password": "admin" }))
        .await;
    login.assert_ok();

    // Bloqueado antes de trocar.
    app.get("/api/cartoes").with_cookies_from(&login).await.assert_status(403);

    // `update_password` renova o fingerprint da sessão atual: o cookie atualizado vem na
    // resposta do `/senha` (o navegador o reaproveita sozinho).
    let trocar = app
        .put("/api/senha")
        .with_cookies_from(&login)
        .json(json!({ "password": "senha-nova-123", "password_confirmation": "senha-nova-123" }))
        .await;
    trocar.assert_ok().assert_json_path("trocarSenha", false);

    // Mesma sessão (cookie renovado) segue válida e o domínio responde.
    app.get("/api/cartoes").with_cookies_from(&trocar).await.assert_ok();

    // A senha provisória não entra mais; a nova entra sem pedir troca.
    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "admin" }))
        .await
        .assert_status(422)
        .assert_guest();

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-nova-123" }))
        .await
        .assert_ok()
        .assert_json_path("trocarSenha", false);
    Ok(())
}

/// Com a senha já definitiva, `/senha` recusa (403): não é um "trocar senha" genérico sem a
/// senha atual. A troca comum é pelo fluxo de e-mail.
#[laravel::test]
async fn senha_ja_definitiva_recusa_a_troca(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/api/senha")
        .acting_as(&user)
        .json(json!({ "password": "senha-nova-123", "password_confirmation": "senha-nova-123" }))
        .await
        .assert_status(403)
        .assert_json_path("code", "senha_ja_definida");
    Ok(())
}

/// Não dá para "trocar" a senha pela própria provisória (que o admin/seed ainda conhece).
#[laravel::test]
async fn nao_pode_repetir_a_senha_provisoria(app: Application) -> laravel::Result<()> {
    // Senha provisória forte, para passar da regra de força e chegar na checagem de reuso.
    let user = create!(User {
        name: "Esther",
        email: "prov@exemplo.com",
        password: "senha-provisoria-1",
        must_change_password: true,
    })
    .await?;

    let login = app
        .post("/api/login")
        .json(json!({ "email": user.email, "password": "senha-provisoria-1" }))
        .await;
    login.assert_ok();

    app.put("/api/senha")
        .with_cookies_from(&login)
        .json(json!({
            "password": "senha-provisoria-1",
            "password_confirmation": "senha-provisoria-1",
        }))
        .await
        .assert_status(422);
    Ok(())
}

/// O seeder padrão cria o admin com senha provisória "admin".
#[laravel::test]
async fn seeder_cria_admin_provisorio(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    app.post("/api/login")
        .json(json!({ "email": "admin@example.com", "password": "admin" }))
        .await
        .assert_ok()
        .assert_json_path("trocarSenha", true);
    Ok(())
}

/// Reexecutar o seeder não duplica o admin nem reverte uma senha já definida.
#[laravel::test]
async fn seeder_e_idempotente_e_nao_redefine_a_senha(app: Application) -> laravel::Result<()> {
    let email = "admin@example.com";
    create!(User {
        name: "Esther",
        email: email,
        password: "senha-propria-123",
        must_change_password: false,
    })
    .await?;

    app.seed(app::seeders::database).await;

    app.assert_database_count("users", 1).await;

    // A senha própria continua valendo; a provisória do seeder, não.
    app.post("/api/login")
        .json(json!({ "email": email, "password": "senha-propria-123" }))
        .await
        .assert_ok()
        .assert_json_path("trocarSenha", false);
    app.post("/api/login")
        .json(json!({ "email": email, "password": "admin" }))
        .await
        .assert_status(422);
    Ok(())
}
