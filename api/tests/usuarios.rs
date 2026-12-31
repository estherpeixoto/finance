//! Rotina restrita de usuários (só admin): listar, cadastrar (comum + provisório), editar e
//! ativar/desativar. Cobre a autorização (não-admin → 403), a desativação (sessão derrubada e
//! login barrado) e as regras de e-mail único.

use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn admin(email: &str) -> laravel::Result<User> {
    create!(User { name: "Admin", email: email, password: "senha-admin-123", is_admin: true }).await
}

async fn comum(email: &str) -> laravel::Result<User> {
    create!(User { name: "Comum", email: email, password: "senha-comum-123" }).await
}

#[laravel::test]
async fn admin_lista_e_cadastra_usuario_provisorio(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;

    app.get("/api/usuarios").acting_as(&adm).await.assert_ok();

    app.post("/api/usuarios")
        .acting_as(&adm)
        .json(json!({ "nome": "Bea", "email": "bea@exemplo.com", "password": "senha-bea-123" }))
        .await
        .assert_status(201)
        .assert_json_path("admin", false)
        .assert_json_path("ativo", true)
        .assert_json_path("trocarSenha", true);

    // O novo usuário entra com a senha dada e é mandado a trocá-la.
    app.post("/api/login")
        .json(json!({ "email": "bea@exemplo.com", "password": "senha-bea-123" }))
        .await
        .assert_ok()
        .assert_json_path("trocarSenha", true)
        .assert_json_path("admin", false);
    Ok(())
}

#[laravel::test]
async fn nao_admin_recebe_403_em_todas_as_rotas(app: Application) -> laravel::Result<()> {
    let usuario = comum("c@exemplo.com").await?;

    app.get("/api/usuarios")
        .acting_as(&usuario)
        .await
        .assert_status(403)
        .assert_json_path("code", "nao_autorizado");
    app.post("/api/usuarios")
        .acting_as(&usuario)
        .json(json!({ "nome": "X", "email": "x@exemplo.com", "password": "senha-xxx-123" }))
        .await
        .assert_status(403);
    app.put("/api/usuarios/1")
        .acting_as(&usuario)
        .json(json!({ "nome": "X", "email": "x@exemplo.com" }))
        .await
        .assert_status(403);
    app.put("/api/usuarios/1/ativacao")
        .acting_as(&usuario)
        .json(json!({ "ativo": false }))
        .await
        .assert_status(403);
    Ok(())
}

/// Admin ainda com senha provisória esbarra no `exige_senha_definitiva` antes do `exige_admin`.
#[laravel::test]
async fn admin_provisorio_e_barrado_pela_senha(app: Application) -> laravel::Result<()> {
    let adm = create!(User {
        name: "Admin",
        email: "a@exemplo.com",
        password: "admin",
        is_admin: true,
        must_change_password: true,
    })
    .await?;

    app.get("/api/usuarios")
        .acting_as(&adm)
        .await
        .assert_status(403)
        .assert_json_path("code", "senha_provisoria");
    Ok(())
}

/// O campo `admin` no corpo é ignorado: o cadastro nunca cria outro admin.
#[laravel::test]
async fn corpo_pedindo_admin_nao_eleva(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;

    app.post("/api/usuarios")
        .acting_as(&adm)
        .json(json!({
            "nome": "Bea",
            "email": "bea@exemplo.com",
            "password": "senha-bea-123",
            "admin": true,
            "isAdmin": true,
            "is_admin": true,
        }))
        .await
        .assert_status(201)
        .assert_json_path("admin", false);
    Ok(())
}

#[laravel::test]
async fn email_duplicado_responde_422_mesmo_com_caixa_diferente(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;
    comum("bea@exemplo.com").await?;

    app.post("/api/usuarios")
        .acting_as(&adm)
        .json(json!({ "nome": "Outra", "email": "bea@exemplo.com", "password": "senha-out-123" }))
        .await
        .assert_status(422);
    app.post("/api/usuarios")
        .acting_as(&adm)
        .json(json!({ "nome": "Outra", "email": "BEA@Exemplo.com", "password": "senha-out-123" }))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn editar_mantendo_o_proprio_email_funciona(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;
    let bea = comum("bea@exemplo.com").await?;

    // Mesmo e-mail, muda o nome: o `ignore` deixa passar.
    app.put(format!("/api/usuarios/{}", bea.id))
        .acting_as(&adm)
        .json(json!({ "nome": "Beatriz", "email": "bea@exemplo.com" }))
        .await
        .assert_ok()
        .assert_json_path("nome", "Beatriz");

    // Trocar para um e-mail já usado (o do admin) → 422.
    app.put(format!("/api/usuarios/{}", bea.id))
        .acting_as(&adm)
        .json(json!({ "nome": "Beatriz", "email": "a@exemplo.com" }))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn admin_nao_desativa_a_propria_conta(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;

    app.put(format!("/api/usuarios/{}/ativacao", adm.id))
        .acting_as(&adm)
        .json(json!({ "ativo": false }))
        .await
        .assert_status(422);
    Ok(())
}

/// Desativar derruba a sessão existente (401) e barra o login; reativar volta a deixar entrar.
#[laravel::test]
async fn desativar_derruba_sessao_e_barra_login(app: Application) -> laravel::Result<()> {
    let adm = admin("a@exemplo.com").await?;
    let bea = comum("bea@exemplo.com").await?;

    let login = app
        .post("/api/login")
        .json(json!({ "email": "bea@exemplo.com", "password": "senha-comum-123" }))
        .await;
    login.assert_ok();
    app.get("/api/me").with_cookies_from(&login).await.assert_ok();

    app.put(format!("/api/usuarios/{}/ativacao", bea.id))
        .acting_as(&adm)
        .json(json!({ "ativo": false }))
        .await
        .assert_ok()
        .assert_json_path("ativo", false);

    // Sessão de antes da desativação: barrada.
    app.get("/api/me").with_cookies_from(&login).await.assert_status(401);
    // Login recusado enquanto desativada.
    app.post("/api/login")
        .json(json!({ "email": "bea@exemplo.com", "password": "senha-comum-123" }))
        .await
        .assert_status(422)
        .assert_guest();

    // Reativar: volta a entrar.
    app.put(format!("/api/usuarios/{}/ativacao", bea.id))
        .acting_as(&adm)
        .json(json!({ "ativo": true }))
        .await
        .assert_ok();
    app.post("/api/login")
        .json(json!({ "email": "bea@exemplo.com", "password": "senha-comum-123" }))
        .await
        .assert_ok();
    Ok(())
}
