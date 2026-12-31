use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn lista_as_categorias_do_seed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.seed(app::seeders::database).await;

    app.get("/api/categorias")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(6)
        .assert_json_fragment(json!({ "nome": "Alimentação" }))
        .assert_json_fragment(json!({ "nome": "Outros" }));
    Ok(())
}
