use laravel::db;
use laravel::testing::prelude::*;

/// Cria cartão, categoria e uma fatura; devolve (categoria_id, fatura_id).
/// Os ids seguem contando entre testes, então sempre use os retornados — nunca 1.
async fn preparar() -> laravel::Result<(i64, i64)> {
    let cartao_id = db::query!(
        "INSERT INTO cartao (nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ('Nubank', '#8a05be', 500000, 3, 10) RETURNING id"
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
    let (categoria_id, fatura_id) = preparar().await?;

    app.post("/api/compras")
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
        .await
        .assert_ok()
        .assert_json_path("totalCentavos", 10000)
        .assert_json_path("status", "aberta")
        .assert_json_count_at("lancamentos", 1);

    Ok(())
}

#[laravel::test]
async fn resto_da_divisao_vai_na_primeira_parcela(app: Application) -> laravel::Result<()> {
    let (categoria_id, fatura_id) = preparar().await?;
    // R$100,03 em 2x → 5002 + 5001.
    app.post("/api/compras")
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
async fn categoria_ou_fatura_inexistente_responde_400(app: Application) -> laravel::Result<()> {
    let (categoria_id, fatura_id) = preparar().await?;
    app.post("/api/compras")
        .json(json!({ "descricao": "X", "categoriaId": 999999, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Categoria não encontrada");

    app.post("/api/compras")
        .json(json!({ "descricao": "X", "categoriaId": categoria_id, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": 999999 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Fatura não encontrada");
    Ok(())
}

#[laravel::test]
async fn arquivar_remove_do_total_e_pagar_muda_status(app: Application) -> laravel::Result<()> {
    let (categoria_id, fatura_id) = preparar().await?;
    app.post("/api/compras")
        .json(json!({ "descricao": "Compra", "categoriaId": categoria_id, "valorTotalCentavos": 8000, "numParcelas": 1, "faturaId": fatura_id }))
        .await
        .assert_created();
    let compra_id =
        db::query!("SELECT id FROM compra ORDER BY id DESC LIMIT 1").scalar::<i64>().await?.unwrap();

    // Arquiva a compra → fatura some do total.
    app.put(format!("/api/compras/{compra_id}/arquivamento"))
        .json(json!({ "arquivar": true }))
        .await
        .assert_ok();
    app.get(format!("/api/faturas/{fatura_id}"))
        .await
        .assert_ok()
        .assert_json_path("totalCentavos", 0);

    // Pagar a fatura → status paga.
    app.put(format!("/api/faturas/{fatura_id}/pagamento"))
        .json(json!({ "paga": true }))
        .await
        .assert_ok();
    app.get(format!("/api/faturas/{fatura_id}"))
        .await
        .assert_ok()
        .assert_json_path("status", "paga");
    Ok(())
}
