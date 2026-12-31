use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn store_e_find_or_create(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/pessoas").acting_as(&user).json(json!({ "nome": "Ana" })).await.assert_ok().assert_json(json!({ "nome": "Ana" }));
    // Idempotente: mesmo nome não duplica.
    app.post("/api/pessoas").acting_as(&user).json(json!({ "nome": "Ana" })).await.assert_ok();
    app.post("/api/pessoas")
        .acting_as(&user)
        .json(json!({ "nome": "  " }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Nome é obrigatório");

    app.get("/api/pessoas").acting_as(&user).await.assert_ok().assert_json_count(1);
    Ok(())
}

#[laravel::test]
async fn eu_resumo_e_lancamentos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;

    app.get("/api/pessoas/eu")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "devoCentavos": 0, "aReceberCentavos": 0, "liquidoCentavos": 0 }));

    let ana = db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, 'Ana') RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();

    app.get("/api/pessoas/resumo")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_fragment(json!({ "pessoa": "Ana", "aReceberCentavos": 0 }));

    app.get(format!("/api/pessoas/{ana}/lancamentos"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("pessoa", "Ana")
        .assert_json_path("totalCentavos", 0)
        .assert_json_count_at("grupos", 0);

    app.get("/api/pessoas/999999/lancamentos").acting_as(&user).await.assert_not_found();
    app.get("/api/pessoas/0/lancamentos")
        .acting_as(&user)
        .await
        .assert_bad_request()
        .assert_json_path("message", "id inválido");
    Ok(())
}
