use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn cm_do_mes(mes: &str) -> laravel::Result<i64> {
    Ok(db::query!("SELECT id FROM conta_mensal WHERE mes_referencia = {mes} ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap())
}

#[laravel::test]
async fn contas_fixas_crud_e_conflito(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/contas-fixas")
        .acting_as(&user)
        .json(json!({ "descricao": "Aluguel", "valorPadraoCentavos": 180000, "diaVencimento": 10 }))
        .await
        .assert_created()
        .assert_json(json!({ "descricao": "Aluguel", "valorPadraoCentavos": 180000 }));

    app.post("/api/contas-fixas")
        .acting_as(&user)
        .json(json!({ "descricao": "Aluguel", "valorPadraoCentavos": 180000, "diaVencimento": 10 }))
        .await
        .assert_status(409)
        .assert_json_path("message", "Já existe uma conta com essa descrição");

    app.get("/api/contas-fixas").acting_as(&user).await.assert_ok().assert_json_count(1);

    let id = db::query!("SELECT id FROM conta_fixa ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.put(format!("/api/contas-fixas/{id}"))
        .acting_as(&user)
        .json(json!({ "descricao": "Aluguel novo", "valorPadraoCentavos": 190000, "diaVencimento": 12 }))
        .await
        .assert_ok()
        .assert_json(json!({ "descricao": "Aluguel novo", "valorPadraoCentavos": 190000 }));

    app.put("/api/contas-fixas/999999")
        .acting_as(&user)
        .json(json!({ "descricao": "X", "valorPadraoCentavos": 1, "diaVencimento": 1 }))
        .await
        .assert_not_found();

    app.put(format!("/api/contas-fixas/{id}/arquivamento"))
        .acting_as(&user)
        .json(json!({ "arquivada": true }))
        .await
        .assert_ok();
    app.get("/api/contas-fixas").acting_as(&user).await.assert_ok().assert_json_count(0);
    Ok(())
}

#[laravel::test]
async fn contas_do_mes_endpoint(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/contas-fixas")
        .acting_as(&user)
        .json(json!({ "descricao": "Aluguel", "valorPadraoCentavos": 180000, "diaVencimento": 10 }))
        .await
        .assert_created();

    app.get("/api/contas?mes=2099-01")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("mes", "2099-01")
        .assert_json_path("totalCentavos", 180000)
        .assert_json_count_at("contas", 1);
    Ok(())
}

#[laravel::test]
async fn importacao_previa_e_confirma(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let csv = "Aluguel;1800,00;10\nLuz;210,00;20";

    app.post("/api/contas/importacao")
        .acting_as(&user)
        .json(json!({ "conteudo": csv }))
        .await
        .assert_ok()
        .assert_json_path("preview", true)
        .assert_json_path("novas", 2)
        .assert_json_path("total", 2);

    app.post("/api/contas/importacao")
        .acting_as(&user)
        .json(json!({ "conteudo": csv, "confirmar": true }))
        .await
        .assert_ok()
        .assert_json_path("preview", false)
        .assert_json_path("novas", 2);
    app.get("/api/contas-fixas").acting_as(&user).await.assert_json_count(2);

    // Reimportar atualiza, não duplica.
    app.post("/api/contas/importacao")
        .acting_as(&user)
        .json(json!({ "conteudo": csv, "confirmar": true }))
        .await
        .assert_ok()
        .assert_json_path("novas", 0)
        .assert_json_path("atualizadas", 2);

    app.post("/api/contas/importacao")
        .acting_as(&user)
        .json(json!({ "conteudo": "   " }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "Arquivo vazio");
    Ok(())
}

#[laravel::test]
async fn divisao_de_conta_mensal_e_divisoes_conta(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let uid = user.id as i64;

    app.post("/api/contas-fixas")
        .acting_as(&user)
        .json(json!({ "descricao": "Luz", "valorPadraoCentavos": 20000, "diaVencimento": 20 }))
        .await
        .assert_created();
    app.get("/api/contas?mes=2099-01").acting_as(&user).await.assert_ok();
    let cm = cm_do_mes("2099-01").await?;

    app.post(format!("/api/contas-mensais/{cm}/divisoes"))
        .acting_as(&user)
        .json(json!({ "nome": "Ana", "valorCentavos": 8000 }))
        .await
        .assert_ok()
        .assert_json(json!({ "valorCentavos": 8000 }));

    app.get(format!("/api/contas-mensais/{cm}/divisoes"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("resumo.valorCentavos", 20000)
        .assert_json_path("resumo.aReceberCentavos", 8000)
        .assert_json_path("resumo.suaParteCentavos", 12000)
        .assert_json_count_at("itens", 1);

    app.post(format!("/api/contas-mensais/{cm}/divisoes"))
        .acting_as(&user)
        .json(json!({ "nome": "Bia", "valorCentavos": 13000 }))
        .await
        .assert_bad_request()
        .assert_json_path("message", "A soma das divisões ultrapassa o valor da conta");

    let div = db::query!("SELECT id FROM divisao_conta ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.put(format!("/api/divisoes-conta/{div}"))
        .acting_as(&user)
        .json(json!({ "valorCentavos": 10000 }))
        .await
        .assert_ok()
        .assert_json(json!({ "valorCentavos": 10000 }));
    app.put(format!("/api/divisoes-conta/{div}/recebimento"))
        .acting_as(&user)
        .json(json!({ "recebido": true }))
        .await
        .assert_ok();
    app.delete(format!("/api/divisoes-conta/{div}"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true }));

    // Editar valor do mês e pagar.
    app.put(format!("/api/contas-mensais/{cm}"))
        .acting_as(&user)
        .json(json!({ "valorCentavos": 25000 }))
        .await
        .assert_ok()
        .assert_json(json!({ "valorCentavos": 25000 }));
    app.put(format!("/api/contas-mensais/{cm}/pagamento"))
        .acting_as(&user)
        .json(json!({ "paga": true }))
        .await
        .assert_ok();

    // Dividir igual entre pessoas (incluirMinhaParte padrão true aqui).
    let ana = db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, 'Ana2') RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    app.post(format!("/api/contas-mensais/{cm}/divisoes/igual"))
        .acting_as(&user)
        .json(json!({ "pessoaIds": [ana] }))
        .await
        .assert_ok()
        .assert_json_count(1);
    Ok(())
}
