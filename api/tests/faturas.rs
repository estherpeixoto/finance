use app::domain::datas::hoje_em_sao_paulo;
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn detalhe_traz_status_total_cartao_e_lancamentos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;
    let hoje = hoje_em_sao_paulo()?;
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
    // Fatura aberta: fechamento hoje (>= hoje ⇒ aberta), independente do calendário.
    let aberta = db::query!(
        "INSERT INTO fatura (cartao_id, mes_referencia, data_fechamento, data_vencimento) \
         VALUES ({cartao_id}, '2099-01', {hoje}, {hoje}) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    let compra_id = db::query!(
        "INSERT INTO compra (cartao_id, descricao, categoria_id, valor_total_centavos, num_parcelas) \
         VALUES ({cartao_id}, 'Mercado', {categoria_id}, 5000, 1) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    db::query!(
        "INSERT INTO parcela (compra_id, fatura_id, numero, valor_centavos) \
         VALUES ({compra_id}, {aberta}, 1, 5000)"
    )
    .insert()
    .await?;

    app.get(format!("/api/faturas/{aberta}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "aberta")
        .assert_json_path("totalCentavos", 5000)
        .assert_json_path("cartao.nome", "Nubank")
        .assert_json_count_at("lancamentos", 1)
        .assert_json_count_at("lancamentosArquivados", 0);

    // Fatura fechada: fechamento no passado (< hoje ⇒ fechada).
    let fechada = db::query!(
        "INSERT INTO fatura (cartao_id, mes_referencia, data_fechamento, data_vencimento) \
         VALUES ({cartao_id}, '2000-01', '2000-01-01', '2000-01-10') RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    app.get(format!("/api/faturas/{fechada}")).acting_as(&user).await.assert_ok().assert_json_path("status", "fechada");

    app.get("/api/faturas/999999").acting_as(&user).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn edita_as_datas_sem_mexer_no_mes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;
    let cartao_id = db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, 'Nubank', '#8a05be', 500000, 3, 10) RETURNING id"
    )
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

    app.put(format!("/api/faturas/{fatura_id}"))
        .acting_as(&user)
        .json(json!({ "dataFechamento": "2027-01-05", "dataVencimento": "2027-01-15" }))
        .await
        .assert_ok()
        .assert_json(json!({
            "mesReferencia": "2027-01",
            "dataFechamento": "2027-01-05",
            "dataVencimento": "2027-01-15"
        }));

    // Vencimento anterior ao fechamento → 400.
    app.put(format!("/api/faturas/{fatura_id}"))
        .acting_as(&user)
        .json(json!({ "dataFechamento": "2027-01-20", "dataVencimento": "2027-01-10" }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "O vencimento não pode ser anterior ao fechamento");

    app.put("/api/faturas/999999")
        .acting_as(&user)
        .json(json!({ "dataFechamento": "2027-01-05", "dataVencimento": "2027-01-15" }))
        .await
        .assert_not_found();
    Ok(())
}
