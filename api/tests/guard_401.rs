//! Nenhuma rota de domínio pode escapar do `Authenticate`. Lista derivada de
//! `route:list` (dez. 2026): públicas são só `/api/version`, `/api/login`,
//! `/api/logout`, `/api/esqueci-senha` e `/api/redefinir-senha`; todo o resto, sem
//! sessão, responde 401.

use laravel::testing::prelude::*;

#[laravel::test]
async fn toda_rota_de_dominio_sem_sessao_responde_401(app: Application) {
    // GET
    for path in [
        "/api/me",
        "/api/cartoes",
        "/api/cartoes/1/faturas",
        "/api/cartoes/1/resumo",
        "/api/categorias",
        "/api/faturas/1",
        "/api/parcelas/1",
        "/api/parcelas/1/divisoes",
        "/api/contas",
        "/api/contas-fixas",
        "/api/contas-mensais/1/divisoes",
        "/api/importadores",
        "/api/pessoas",
        "/api/pessoas/eu",
        "/api/pessoas/resumo",
        "/api/pessoas/1/lancamentos",
        "/api/usuarios",
    ] {
        app.get(path).await.assert_status(401);
    }

    // POST
    for path in [
        "/api/cartoes",
        "/api/compras",
        "/api/parcelas/1/divisoes",
        "/api/parcelas/1/divisoes/igual",
        "/api/contas/importacao",
        "/api/contas-fixas",
        "/api/contas-mensais/1/divisoes",
        "/api/contas-mensais/1/divisoes/igual",
        "/api/importacoes",
        "/api/pessoas",
        "/api/usuarios",
    ] {
        app.post(path).await.assert_status(401);
    }

    // PUT
    for path in [
        "/api/cartoes/1",
        "/api/compras/1",
        "/api/compras/1/arquivamento",
        "/api/compras/1/nome",
        "/api/faturas/1",
        "/api/faturas/1/pagamento",
        "/api/divisoes/1",
        "/api/divisoes/1/recebimento",
        "/api/contas-fixas/1",
        "/api/contas-fixas/1/arquivamento",
        "/api/contas-mensais/1",
        "/api/contas-mensais/1/pagamento",
        "/api/divisoes-conta/1",
        "/api/divisoes-conta/1/recebimento",
        "/api/usuarios/1",
        "/api/usuarios/1/ativacao",
    ] {
        app.put(path).await.assert_status(401);
    }

    // DELETE
    for path in ["/api/compras/1", "/api/divisoes/1", "/api/divisoes-conta/1"] {
        app.delete(path).await.assert_status(401);
    }
}

#[laravel::test]
async fn rotas_publicas_nao_exigem_sessao(app: Application) {
    app.get("/api/version").await.assert_ok();
    // Sem corpo, caem na validação (422), não no guard (401) — logo, são públicas.
    app.post("/api/login").json(json!({})).await.assert_status(422);
    app.post("/api/esqueci-senha").json(json!({})).await.assert_status(422);
    app.post("/api/redefinir-senha").json(json!({})).await.assert_status(422);
}
