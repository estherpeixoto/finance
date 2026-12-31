//! Isolamento multiusuário ponta a ponta. A monta o grafo inteiro; B tenta tudo e só
//! enxerga/mexe no que é seu. Para outro dono: **404** (nunca 200, nunca vazamento).
//!
//! Controles positivos: a mesma rota/método que dá 404 para B responde para A — senão o
//! 404 poderia vir de um caminho errado, não da posse. E os dois usuários têm dados, então
//! um vazamento numa listagem muda a contagem.

use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

fn cartao_json() -> serde_json::Value {
    json!({ "nome": "Cartão", "cor": "#8a05be", "limiteCentavos": 500000, "diaFechamento": 3, "diaVencimento": 10 })
}

async fn id_um(sql_pronto: db::Query<'_>) -> laravel::Result<i64> {
    Ok(sql_pronto.scalar::<i64>().await?.unwrap())
}

/// cartão → fatura aberta → compra 1x → parcela, tudo do usuário logado `user`.
/// Devolve (cartao_id, fatura_id, compra_id, parcela_id).
async fn grafo_cartao(app: &Application, user: &User, cat: i64) -> laravel::Result<(i64, i64, i64, i64)> {
    app.post("/api/cartoes").acting_as(user).json(cartao_json()).await.assert_created();
    let uid = user.id as i64;
    let cartao = id_um(db::query!("SELECT id FROM cartao WHERE user_id = {uid} ORDER BY id DESC LIMIT 1")).await?;

    // GET faturas cria a fatura aberta.
    app.get(format!("/api/cartoes/{cartao}/faturas")).acting_as(user).await.assert_ok();
    let fatura = id_um(db::query!("SELECT id FROM fatura WHERE cartao_id = {cartao} ORDER BY id ASC LIMIT 1")).await?;

    app.post("/api/compras")
        .acting_as(user)
        .json(json!({ "descricao": "Compra", "categoriaId": cat, "valorTotalCentavos": 10000, "numParcelas": 1, "faturaId": fatura }))
        .await
        .assert_created();
    let compra = id_um(db::query!("SELECT id FROM compra WHERE cartao_id = {cartao} ORDER BY id DESC LIMIT 1")).await?;
    let parcela = id_um(db::query!("SELECT id FROM parcela WHERE compra_id = {compra} LIMIT 1")).await?;
    Ok((cartao, fatura, compra, parcela))
}

#[laravel::test]
async fn b_nao_ve_nem_mexe_no_que_e_de_a(app: Application) -> laravel::Result<()> {
    let ua = User::factory().create().await?;
    let ub = User::factory().create().await?;
    let a = ua.id as i64;
    let cat = id_um(db::query!("INSERT INTO categoria (nome) VALUES ('Mercado') RETURNING id")).await?;

    // ---- Grafo completo de A ----
    let (cartao_a, fatura_a, compra_a, parcela_a) = grafo_cartao(&app, &ua, cat).await?;

    app.post(format!("/api/parcelas/{parcela_a}/divisoes"))
        .acting_as(&ua)
        .json(json!({ "nome": "AnaA", "valorCentavos": 4000 }))
        .await
        .assert_ok();
    let divisao_a = id_um(db::query!("SELECT id FROM divisao WHERE parcela_id = {parcela_a} LIMIT 1")).await?;
    let pessoa_a = id_um(db::query!("SELECT id FROM pessoa WHERE user_id = {a} LIMIT 1")).await?;

    app.post("/api/contas-fixas")
        .acting_as(&ua)
        .json(json!({ "descricao": "LuzA", "valorPadraoCentavos": 20000, "diaVencimento": 20 }))
        .await
        .assert_created();
    let conta_fixa_a = id_um(db::query!("SELECT id FROM conta_fixa WHERE user_id = {a} LIMIT 1")).await?;
    app.get("/api/contas?mes=2099-01").acting_as(&ua).await.assert_ok();
    let cm_a = id_um(db::query!(
        "SELECT cm.id FROM conta_mensal cm JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id WHERE cf.user_id = {a} LIMIT 1"
    )).await?;
    app.post(format!("/api/contas-mensais/{cm_a}/divisoes"))
        .acting_as(&ua)
        .json(json!({ "nome": "BiaA", "valorCentavos": 5000 }))
        .await
        .assert_ok();
    let divisao_conta_a = id_um(db::query!("SELECT id FROM divisao_conta WHERE conta_mensal_id = {cm_a} LIMIT 1")).await?;

    // ---- Controles positivos: para A, as mesmas rotas respondem (não-404) ----
    app.get(format!("/api/cartoes/{cartao_a}/resumo")).acting_as(&ua).await.assert_ok();
    app.get(format!("/api/faturas/{fatura_a}")).acting_as(&ua).await.assert_ok();
    app.get(format!("/api/parcelas/{parcela_a}")).acting_as(&ua).await.assert_ok();
    app.get(format!("/api/parcelas/{parcela_a}/divisoes")).acting_as(&ua).await.assert_ok();
    app.get(format!("/api/contas-mensais/{cm_a}/divisoes")).acting_as(&ua).await.assert_ok();
    app.get(format!("/api/pessoas/{pessoa_a}/lancamentos")).acting_as(&ua).await.assert_ok();

    // ---- B tem o próprio grafo (para as listagens não ficarem vazias) ----
    let b = ub.id as i64;
    let (_cb, _fb, compra_b, parcela_b) = grafo_cartao(&app, &ub, cat).await?;
    // Mesmos nomes que A: o unique composto (user_id, nome | descricao) deixa coexistir.
    app.post("/api/pessoas").acting_as(&ub).json(json!({ "nome": "AnaA" })).await.assert_ok();
    app.post("/api/contas-fixas")
        .acting_as(&ub)
        .json(json!({ "descricao": "LuzA", "valorPadraoCentavos": 10000, "diaVencimento": 15 }))
        .await
        .assert_created();
    app.get("/api/contas?mes=2099-01").acting_as(&ub).await.assert_ok();
    let cm_b = id_um(db::query!(
        "SELECT cm.id FROM conta_mensal cm JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id WHERE cf.user_id = {b} LIMIT 1"
    )).await?;

    // ---- B tenta os ids de A: 404 em tudo (GET/PUT/DELETE por id na URL) ----
    for path in [
        format!("/api/cartoes/{cartao_a}/faturas"),
        format!("/api/cartoes/{cartao_a}/resumo"),
        format!("/api/faturas/{fatura_a}"),
        format!("/api/parcelas/{parcela_a}"),
        format!("/api/parcelas/{parcela_a}/divisoes"),
        format!("/api/contas-mensais/{cm_a}/divisoes"),
        format!("/api/pessoas/{pessoa_a}/lancamentos"),
    ] {
        app.get(path).acting_as(&ub).await.assert_not_found();
    }
    for path in [format!("/api/compras/{compra_a}"), format!("/api/divisoes/{divisao_a}"), format!("/api/divisoes-conta/{divisao_conta_a}")] {
        app.delete(path).acting_as(&ub).await.assert_not_found();
    }

    // PUT com corpo VÁLIDO (senão pararia na validação antes da posse).
    app.put(format!("/api/cartoes/{cartao_a}")).acting_as(&ub).json(cartao_json()).await.assert_not_found();
    app.put(format!("/api/compras/{compra_a}"))
        .acting_as(&ub)
        .json(json!({ "descricao": "x", "categoriaId": cat, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_a }))
        .await
        .assert_not_found();
    app.put(format!("/api/compras/{compra_a}/arquivamento")).acting_as(&ub).json(json!({ "arquivar": true })).await.assert_not_found();
    app.put(format!("/api/compras/{compra_a}/nome")).acting_as(&ub).json(json!({ "descricao": "x" })).await.assert_not_found();
    app.put(format!("/api/faturas/{fatura_a}")).acting_as(&ub).json(json!({ "dataFechamento": "2027-01-05", "dataVencimento": "2027-01-15" })).await.assert_not_found();
    app.put(format!("/api/faturas/{fatura_a}/pagamento")).acting_as(&ub).json(json!({ "paga": true })).await.assert_not_found();
    app.put(format!("/api/divisoes/{divisao_a}")).acting_as(&ub).json(json!({ "valorCentavos": 100 })).await.assert_not_found();
    app.put(format!("/api/divisoes/{divisao_a}/recebimento")).acting_as(&ub).json(json!({ "recebido": true })).await.assert_not_found();
    app.put(format!("/api/contas-fixas/{conta_fixa_a}")).acting_as(&ub).json(json!({ "descricao": "x", "valorPadraoCentavos": 100, "diaVencimento": 1 })).await.assert_not_found();
    app.put(format!("/api/contas-fixas/{conta_fixa_a}/arquivamento")).acting_as(&ub).json(json!({ "arquivada": true })).await.assert_not_found();
    app.put(format!("/api/contas-mensais/{cm_a}")).acting_as(&ub).json(json!({ "valorCentavos": 100 })).await.assert_not_found();
    app.put(format!("/api/contas-mensais/{cm_a}/pagamento")).acting_as(&ub).json(json!({ "paga": true })).await.assert_not_found();
    app.put(format!("/api/divisoes-conta/{divisao_conta_a}")).acting_as(&ub).json(json!({ "valorCentavos": 100 })).await.assert_not_found();
    app.put(format!("/api/divisoes-conta/{divisao_conta_a}/recebimento")).acting_as(&ub).json(json!({ "recebido": true })).await.assert_not_found();

    // POST por id de A na URL (corpo válido; posse roda antes).
    app.post(format!("/api/parcelas/{parcela_a}/divisoes")).acting_as(&ub).json(json!({ "nome": "x", "valorCentavos": 100 })).await.assert_not_found();
    app.post(format!("/api/parcelas/{parcela_a}/divisoes/igual")).acting_as(&ub).json(json!({ "pessoaIds": [1] })).await.assert_not_found();
    app.post(format!("/api/contas-mensais/{cm_a}/divisoes")).acting_as(&ub).json(json!({ "nome": "x", "valorCentavos": 100 })).await.assert_not_found();
    app.post(format!("/api/contas-mensais/{cm_a}/divisoes/igual")).acting_as(&ub).json(json!({ "pessoaIds": [1] })).await.assert_not_found();

    // ---- Ids de A no CORPO (não na URL): também 404 ----
    // faturaId de A ao criar compra como B.
    app.post("/api/compras")
        .acting_as(&ub)
        .json(json!({ "descricao": "x", "categoriaId": cat, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_a }))
        .await
        .assert_not_found();
    // cartaoId de A ao importar como B.
    app.post("/api/importacoes")
        .acting_as(&ub)
        .json(json!({ "origem": "nubank", "cartaoId": cartao_a, "conteudo": "date,title,amount\n2026-12-07,X,\"10,00\"", "vencimento": "2027-01-14" }))
        .await
        .assert_not_found();
    // pessoaId de A ao dividir igual uma parcela DE B (B dona da parcela, pessoa é de A).
    app.post(format!("/api/parcelas/{parcela_b}/divisoes/igual"))
        .acting_as(&ub)
        .json(json!({ "pessoaIds": [pessoa_a] }))
        .await
        .assert_not_found();
    // pessoaId de A numa divisão única (parcela e conta de B).
    app.post(format!("/api/parcelas/{parcela_b}/divisoes"))
        .acting_as(&ub)
        .json(json!({ "pessoaId": pessoa_a, "valorCentavos": 100 }))
        .await
        .assert_not_found();
    app.post(format!("/api/contas-mensais/{cm_b}/divisoes"))
        .acting_as(&ub)
        .json(json!({ "pessoaId": pessoa_a, "valorCentavos": 100 }))
        .await
        .assert_not_found();
    app.post(format!("/api/contas-mensais/{cm_b}/divisoes/igual"))
        .acting_as(&ub)
        .json(json!({ "pessoaIds": [pessoa_a] }))
        .await
        .assert_not_found();
    // faturaId de A ao EDITAR uma compra que é de B (posse da compra passa; a da fatura não).
    app.put(format!("/api/compras/{compra_b}"))
        .acting_as(&ub)
        .json(json!({ "descricao": "x", "categoriaId": cat, "valorTotalCentavos": 100, "numParcelas": 1, "faturaId": fatura_a }))
        .await
        .assert_not_found();

    // ---- Listagens de B: só o que é de B (um vazamento mudaria a contagem) ----
    app.get("/api/cartoes").acting_as(&ub).await.assert_ok().assert_json_count(1);
    app.get("/api/pessoas").acting_as(&ub).await.assert_ok().assert_json_count(1);
    app.get("/api/contas-fixas").acting_as(&ub).await.assert_ok().assert_json_count(1);
    app.get("/api/contas?mes=2099-01").acting_as(&ub).await.assert_ok().assert_json_count_at("contas", 1);
    app.get("/api/pessoas/resumo").acting_as(&ub).await.assert_ok().assert_json_count(1);
    // B não tem divisões: o a receber é 0 (nunca os 4000/5000 de A).
    app.get("/api/pessoas/eu").acting_as(&ub).await.assert_ok().assert_json_path("aReceberCentavos", 0);

    // ---- Sem efeito colateral: os dados de A seguem intactos ----
    app.get("/api/cartoes").acting_as(&ua).await.assert_ok().assert_json_count(1);
    // A tem duas pessoas: "AnaA" (divisão da parcela) e "BiaA" (divisão da conta).
    app.get("/api/pessoas").acting_as(&ua).await.assert_ok().assert_json_count(2);
    // A tem uma conta "LuzA"; o "LuzA" de B não a afetou (unique composto por dono).
    app.get("/api/contas-fixas").acting_as(&ua).await.assert_ok().assert_json_count(1);
    app.get(format!("/api/parcelas/{parcela_a}/divisoes"))
        .acting_as(&ua)
        .await
        .assert_json_path("resumo.aReceberCentavos", 4000);
    app.get(format!("/api/contas-mensais/{cm_a}/divisoes"))
        .acting_as(&ua)
        .await
        .assert_json_path("resumo.aReceberCentavos", 5000);
    Ok(())
}
