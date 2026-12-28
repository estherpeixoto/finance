use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

/// Cria cartão (do `uid`), categoria e uma fatura; devolve (categoria_id, fatura_id).
/// Os ids seguem contando entre testes, então sempre use os retornados — nunca 1.
async fn preparar(uid: i64) -> laravel::Result<(i64, i64)> {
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
    Ok((categoria_id, fatura_id))
}

#[laravel::test]
async fn cria_compra_parcelada_distribuindo_pelas_faturas(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;

    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({
            "descricao": "Mercado", "categoriaId": categoria_id, "valorTotalCentavos": 30000,
            "numParcelas": 3, "faturaId": fatura_id
        }))
        .await
        .assert_created()
        .assert_json(json!({ "descricao": "Mercado", "numParcelas": 3, "valorTotalCentavos": 30000 }));

    let qtd = db::query!("SELECT count(*)::bigint FROM parcela").scalar::<i64>().await?.unwrap();
    assert_eq!(qtd, 3);
    let soma = db::query!("SELECT coalesce(sum(valor_centavos), 0)::bigint FROM parcela")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(soma, 30000);
    // 3 faturas distintas (a inicial + 2 criadas por proxima_fatura).
    let faturas = db::query!("SELECT count(*)::bigint FROM fatura").scalar::<i64>().await?.unwrap();
    assert_eq!(faturas, 3);

    // Detalhe da fatura inicial: parcela 1 = 10000, um lançamento.
    app.get(format!("/api/faturas/{fatura_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("totalCentavos", 10000)
        .assert_json_count_at("lancamentos", 1);

    Ok(())
}

#[laravel::test]
async fn edita_compra_recria_as_parcelas(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "Mercado", "categoriaId": categoria_id, "valorTotalCentavos": 30000, "numParcelas": 3, "faturaId": fatura_id }))
        .await
        .assert_created();
    let compra_id =
        db::query!("SELECT id FROM compra ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    // Reeditar para 2x de R$200 → recria as parcelas (2 agora), soma 20000.
    app.put(format!("/api/compras/{compra_id}"))
        .acting_as(&user)
        .json(json!({ "descricao": "Mercado", "categoriaId": categoria_id, "valorTotalCentavos": 20000, "numParcelas": 2, "faturaId": fatura_id }))
        .await
        .assert_ok()
        .assert_json(json!({ "valorTotalCentavos": 20000, "numParcelas": 2 }));

    let qtd = db::query!("SELECT count(*)::bigint FROM parcela WHERE compra_id = {compra_id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(qtd, 2);
    let soma = db::query!("SELECT coalesce(sum(valor_centavos), 0)::bigint FROM parcela WHERE compra_id = {compra_id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(soma, 20000);

    app.put("/api/compras/999999")
        .acting_as(&user)
        .json(json!({ "descricao": "X", "categoriaId": categoria_id, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn exclui_compra_remove_as_parcelas(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "Mercado", "categoriaId": categoria_id, "valorTotalCentavos": 30000, "numParcelas": 3, "faturaId": fatura_id }))
        .await
        .assert_created();
    let compra_id =
        db::query!("SELECT id FROM compra ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    app.delete(format!("/api/compras/{compra_id}")).acting_as(&user).await.assert_no_content();

    let parcelas = db::query!("SELECT count(*)::bigint FROM parcela WHERE compra_id = {compra_id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(parcelas, 0);

    // Excluir de novo → 404.
    app.delete(format!("/api/compras/{compra_id}")).acting_as(&user).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn renomeia_o_lancamento(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "iFood", "categoriaId": categoria_id, "valorTotalCentavos": 5000, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_created();
    let compra_id =
        db::query!("SELECT id FROM compra ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    app.put(format!("/api/compras/{compra_id}/nome"))
        .acting_as(&user)
        .json(json!({ "descricao": "Jantar de sexta" }))
        .await
        .assert_ok()
        .assert_json(json!({ "descricao": "Jantar de sexta" }));

    app.put(format!("/api/compras/{compra_id}/nome"))
        .acting_as(&user)
        .json(json!({ "descricao": "   " }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Descrição é obrigatória");

    app.put("/api/compras/999999/nome")
        .acting_as(&user)
        .json(json!({ "descricao": "X" }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn resto_da_divisao_vai_na_primeira_parcela(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    // R$100,03 em 2x → 5002 + 5001.
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({
            "descricao": "Ímpar", "categoriaId": categoria_id, "valorTotalCentavos": 10003,
            "numParcelas": 2, "faturaId": fatura_id
        }))
        .await
        .assert_created();

    let p1 = db::query!("SELECT valor_centavos FROM parcela WHERE numero = 1")
        .scalar::<i64>()
        .await?
        .unwrap();
    let p2 = db::query!("SELECT valor_centavos FROM parcela WHERE numero = 2")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(p1, 5002);
    assert_eq!(p2, 5001);
    Ok(())
}

#[laravel::test]
async fn categoria_inexistente_400_e_fatura_inexistente_404(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "X", "categoriaId": 999999, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Categoria não encontrada");

    // Fatura inexistente agora passa pela checagem de posse → 404.
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "X", "categoriaId": categoria_id, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": 999999 }))
        .await
        .assert_not_found()
        .assert_json_path("message", "Fatura não encontrada");
    Ok(())
}

#[laravel::test]
async fn arquivar_remove_do_total_e_pagar_muda_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (categoria_id, fatura_id) = preparar(user.id as i64).await?;
    app.post("/api/compras")
        .acting_as(&user)
        .json(json!({ "descricao": "Compra", "categoriaId": categoria_id, "valorTotalCentavos": 8000, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_created();
    let compra_id =
        db::query!("SELECT id FROM compra ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    // Arquiva a compra → fatura some do total.
    app.put(format!("/api/compras/{compra_id}/arquivamento"))
        .acting_as(&user)
        .json(json!({ "arquivar": true }))
        .await
        .assert_ok();
    app.get(format!("/api/faturas/{fatura_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("totalCentavos", 0);

    // Pagar a fatura → status paga.
    app.put(format!("/api/faturas/{fatura_id}/pagamento"))
        .acting_as(&user)
        .json(json!({ "paga": true }))
        .await
        .assert_ok();
    app.get(format!("/api/faturas/{fatura_id}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "paga");
    Ok(())
}
