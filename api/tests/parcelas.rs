use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

/// Detalhe de um lançamento (parcela): dados da compra, da fatura e o resumo da divisão.
#[laravel::test]
async fn detalhe_do_lancamento(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;
    let cartao_id = db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, 'Nubank', '#8a05be', 500000, 3, 10) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let categoria_id = db::query!("INSERT INTO categoria (nome) VALUES ('Mercado') RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let fatura_id = db::query!(
        "INSERT INTO fatura (cartao_id, mes_referencia, data_fechamento, data_vencimento) \
         VALUES ({cartao_id}, '2027-01', '2027-01-03', '2027-01-10') RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let compra_id = db::query!(
        "INSERT INTO compra (cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas) \
         VALUES ({cartao_id}, 'Notebook', {categoria_id}, 20000, 2) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let parcela_id = db::query!(
        "INSERT INTO parcela (compra_id, fatura_id, numero, valor_centavos) \
         VALUES ({compra_id}, {fatura_id}, 1, 10000) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();

    app.get(format!("/api/parcelas/{parcela_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("numero", 1)
        .assert_json_path("valorCentavos", 10000)
        .assert_json_path("compra.descricao", "Notebook")
        .assert_json_path("compra.numParcelas", 2)
        .assert_json_path("compra.categoria", "Mercado")
        .assert_json_path("fatura.mesReferencia", "2027-01")
        .assert_json_path("divisao.valorParcelaCentavos", 10000)
        .assert_json_path("divisao.suaParteCentavos", 10000);

    app.get("/api/parcelas/999999").acting_as(&user).await.assert_not_found();
    Ok(())
}
