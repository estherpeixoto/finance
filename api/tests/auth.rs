//! Login / logout / sessão. O domínio inteiro fica atrás do `Authenticate`; aqui
//! cobrimos a borda de autenticação (o isolamento por usuário vive em `isolamento.rs`).

use app::models::User;
use laravel::testing::prelude::*;

/// A UserFactory cria a senha "password"; o login usa o e-mail do usuário.
#[laravel::test]
async fn login_valido_entra_e_devolve_o_usuario(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user)
        .assert_json_path("email", user.email.clone());
    Ok(())
}

#[laravel::test]
async fn senha_errada_responde_422_e_segue_guest(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "errada" }))
        .await
        .assert_status(422)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn me_sem_sessao_responde_401(app: Application) {
    app.get("/api/me").await.assert_status(401);
}

#[laravel::test]
async fn me_com_sessao_devolve_o_usuario(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/me").acting_as(&user).await.assert_ok().assert_json_path("id", user.id as i64);
    Ok(())
}

/// O cookie de sessão do login vale para a requisição seguinte.
#[laravel::test]
async fn sessao_do_login_vale_para_a_proxima_requisicao(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let login = app
        .post("/api/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;
    login.assert_ok();

    app.get("/api/me").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn logout_encerra_a_sessao(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/logout").acting_as(&user).await.assert_ok().assert_guest();
    Ok(())
}

/// Guest em /api/logout não quebra (o front chama logout ao expirar a sessão).
#[laravel::test]
async fn logout_sem_sessao_nao_quebra(app: Application) {
    app.post("/api/logout").await.assert_ok();
}

/// Depois de 5 tentativas erradas, o throttle trava até a senha certa (ainda 422).
#[laravel::test]
async fn throttle_trava_apos_cinco_tentativas(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/api/login")
            .json(json!({ "email": user.email, "password": "errada" }))
            .await
            .assert_status(422);
    }

    app.post("/api/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(422)
        .assert_guest();
    Ok(())
}
