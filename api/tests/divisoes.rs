use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

/// Cartão (do `uid`) + categoria + fatura + compra à vista; devolve a parcela_id (valor 10000).
async fn preparar_parcela(uid: i64) -> laravel::Result<i64> {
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
         VALUES ({cartao_id}, 'Jantar', {categoria_id}, 10000, 1) RETURNING id"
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
    Ok(parcela_id)
}

#[laravel::test]
async fn cria_edita_recebe_e_remove_uma_divisao(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let parcela_id = preparar_parcela(user.id as i64).await?;

    // Cria divisão por nome (cria a pessoa Ana).
    app.post(format!("/api/parcelas/{parcela_id}/divisoes"))
        .acting_as(&user)
        .json(json!({ "nome": "Ana", "valorCentavos": 4000 }))
        .await
        .assert_ok()
        .assert_json(json!({ "valorCentavos": 4000 }));
    let divisao_id =
        db::query!("SELECT id FROM divisao ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    app.get(format!("/api/parcelas/{parcela_id}/divisoes"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("resumo.valorParcelaCentavos", 10000)
        .assert_json_path("resumo.divididoCentavos", 4000)
        .assert_json_path("resumo.aReceberCentavos", 4000)
        .assert_json_path("resumo.suaParteCentavos", 6000)
        .assert_json_count_at("itens", 1);

    // Soma que ultrapassa o valor da parcela → 400.
    app.post(format!("/api/parcelas/{parcela_id}/divisoes"))
        .acting_as(&user)
        .json(json!({ "nome": "Bia", "valorCentavos": 7000 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "A soma das divisões ultrapassa o valor da parcela");

    // Edita o valor da divisão.
    app.put(format!("/api/divisoes/{divisao_id}")).acting_as(&user).json(json!({ "valorCentavos": 5000 })).await.assert_ok();
    app.get(format!("/api/parcelas/{parcela_id}/divisoes"))
        .acting_as(&user)
        .await
        .assert_json_path("resumo.suaParteCentavos", 5000);

    // Marca recebido → a receber zera.
    app.put(format!("/api/divisoes/{divisao_id}/recebimento")).acting_as(&user).json(json!({ "recebido": true })).await.assert_ok();
    app.get(format!("/api/parcelas/{parcela_id}/divisoes")).acting_as(&user).await.assert_json_path("resumo.aReceberCentavos", 0);

    // Remove.
    app.delete(format!("/api/divisoes/{divisao_id}")).acting_as(&user).await.assert_ok().assert_json(json!({ "ok": true }));
    app.get(format!("/api/parcelas/{parcela_id}/divisoes")).acting_as(&user).await.assert_json_count_at("itens", 0);
    Ok(())
}

#[laravel::test]
async fn divide_igual_entre_pessoas(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;
    let parcela_id = preparar_parcela(uid).await?;
    let ana = db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, 'Ana') RETURNING id").scalar::<i64>().await?.unwrap();
    let bia = db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, 'Bia') RETURNING id").scalar::<i64>().await?.unwrap();

    // Sem a minha parte: 10000 / 2 = 5000 cada.
    app.post(format!("/api/parcelas/{parcela_id}/divisoes/igual"))
        .acting_as(&user)
        .json(json!({ "pessoaIds": [ana, bia], "incluirMinhaParte": false }))
        .await
        .assert_ok()
        .assert_json_count(2);

    let soma = db::query!("SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(soma, 10000);

    // Com a minha parte: 10000 / 3 → resto na minha (fatia 1); as pessoas ficam com 3333 cada.
    app.post(format!("/api/parcelas/{parcela_id}/divisoes/igual"))
        .acting_as(&user)
        .json(json!({ "pessoaIds": [ana, bia], "incluirMinhaParte": true }))
        .await
        .assert_ok();
    let soma_pessoas = db::query!("SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(soma_pessoas, 6666);
    Ok(())
}

/// `totais_por_pessoa` e `lancamentos_da_pessoa` (base dos endpoints de pessoas, R5)
/// testadas no nível de domínio — o contrato camelCase sai da serialização.
#[laravel::test]
async fn totais_e_lancamentos_por_pessoa(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let user = User::factory().create().await?;
    let uid = user.id as i64;
    let parcela_id = preparar_parcela(uid).await?;
    let ana = db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, 'Ana') RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    db::query!(
        "INSERT INTO divisao (parcela_id, pessoa_id, valor_centavos) VALUES ({parcela_id}, {ana}, 4000)"
    )
    .insert()
    .await?;

    let totais = app::domain::divisao::totais_por_pessoa(uid).await?;
    let v = serde_json::to_value(&totais)?;
    assert_eq!(v[0]["pessoa"], json!("Ana"));
    assert_eq!(v[0]["aReceberCentavos"], json!(4000));

    let lancamentos = app::domain::divisao::lancamentos_da_pessoa(ana).await?;
    let v = serde_json::to_value(&lancamentos)?;
    assert_eq!(v.as_array().unwrap().len(), 1);
    assert_eq!(v[0]["origem"], json!("cartao"));
    assert_eq!(v[0]["cartao"], json!("Nubank"));
    assert_eq!(v[0]["valorCentavos"], json!(4000));
    Ok(())
}
