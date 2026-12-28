use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

fn novo_cartao() -> serde_json::Value {
    json!({
        "nome": "Nubank",
        "cor": "#8a05be",
        "limiteCentavos": 500000,
        "diaFechamento": 3,
        "diaVencimento": 10,
    })
}

/// Cria um cartão (como `user`) e devolve o id que o banco atribuiu (não assuma 1: os
/// ids seguem contando de um teste para o outro — ver docs de testing).
async fn criar_cartao(app: &Application, user: &User) -> laravel::Result<i64> {
    app.post("/api/cartoes").acting_as(user).json(novo_cartao()).await.assert_created();
    Ok(db::query!("SELECT id FROM cartao ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap())
}

#[laravel::test]
async fn cria_e_lista_cartoes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/cartoes")
        .acting_as(&user)
        .json(novo_cartao())
        .await
        .assert_created()
        .assert_json(json!({
            "nome": "Nubank",
            "cor": "#8a05be",
            "limiteCentavos": 500000,
            "diaFechamento": 3,
            "diaVencimento": 10,
        }));

    app.get("/api/cartoes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!([{ "nome": "Nubank", "limiteCentavos": 500000 }]));
    Ok(())
}

#[laravel::test]
async fn resumo_cria_e_devolve_a_fatura_aberta(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = criar_cartao(&app, &user).await?;

    app.get(format!("/api/cartoes/{id}/resumo"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("cartao.limiteCentavos", 500000)
        .assert_json_path("faturaAberta.status", "aberta")
        .assert_json_path("faturaAberta.totalCentavos", 0)
        .assert_json_path("limiteDisponivelCentavos", 500000)
        .assert_json_path("comprometidoFuturoCentavos", 0)
        .assert_json_count_at("proximasFaturas", 0)
        .assert_json_count_at("ultimosLancamentos", 0);
    Ok(())
}

#[laravel::test]
async fn faturas_cria_a_aberta_e_lista_com_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = criar_cartao(&app, &user).await?;

    app.get(format!("/api/cartoes/{id}/faturas"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.status", "aberta")
        .assert_json_path("0.totalCentavos", 0);

    app.get("/api/cartoes/999999/faturas").acting_as(&user).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn edita_um_cartao(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = criar_cartao(&app, &user).await?;

    app.put(format!("/api/cartoes/{id}"))
        .acting_as(&user)
        .json(json!({
            "nome": "Nubank Roxo",
            "cor": "#820ad1",
            "limiteCentavos": 700000,
            "diaFechamento": 5,
            "diaVencimento": 12,
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "nome": "Nubank Roxo", "limiteCentavos": 700000 }));
    Ok(())
}

#[laravel::test]
async fn editar_cartao_inexistente_responde_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.put("/api/cartoes/999999").acting_as(&user).json(novo_cartao()).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn dados_invalidos_respondem_400_com_a_mensagem(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/cartoes")
        .acting_as(&user)
        .json(json!({ "nome": "  ", "cor": "#8a05be", "limiteCentavos": 1, "diaFechamento": 3, "diaVencimento": 10 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Nome é obrigatório");

    app.post("/api/cartoes")
        .acting_as(&user)
        .json(json!({ "nome": "X", "cor": "roxo", "limiteCentavos": 1, "diaFechamento": 3, "diaVencimento": 10 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Cor deve ser um hex #RRGGBB");

    app.post("/api/cartoes")
        .acting_as(&user)
        .json(json!({ "nome": "X", "cor": "#8a05be", "limiteCentavos": 1, "diaFechamento": 0, "diaVencimento": 10 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Dia de fechamento deve ser inteiro de 1 a 31");
    Ok(())
}
