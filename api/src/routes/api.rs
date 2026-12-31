use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::middleware::{bloqueia_desativado, exige_admin, exige_senha_definitiva};
use crate::http::handlers::{
    auth, cartoes, categorias, compras, contas, contas_fixas, contas_mensais, divisoes,
    divisoes_conta, faturas, importacoes, importadores, parcelas, pessoas, usuarios,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Autenticação (públicas: sem o guard).
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);
    route.post("/esqueci-senha", auth::esqueci_senha);
    route.post("/redefinir-senha", auth::redefinir_senha);

    // Tudo abaixo exige sessão (guest em rota JSON → 401) e conta ativa (desativada → 401).
    route.middleware((Authenticate, bloqueia_desativado)).group(protegidas);
}

/// Rotas atrás do `Authenticate`. `/me` e `/senha` ficam acessíveis mesmo com a senha
/// provisória, para o usuário conseguir se orientar e trocá-la; o resto do domínio exige
/// senha definitiva (`exige_senha_definitiva` responde 403 enquanto não trocar).
fn protegidas(route: &mut Router) {
    route.get("/me", auth::me);
    route.put("/senha", auth::trocar_senha);

    route.middleware(exige_senha_definitiva).group(dominio);
}

/// Domínio: bloqueado enquanto a senha for provisória.
fn dominio(route: &mut Router) {
    // Usuários: rotina restrita (só admin). Dentro do domínio ⇒ exige senha definitiva.
    route.middleware(exige_admin).group(usuarios_admin);

    // Cartões
    route.get("/cartoes", cartoes::index);
    route.post("/cartoes", cartoes::store);
    route.put("/cartoes/{id}", cartoes::update);
    route.get("/cartoes/{id}/faturas", cartoes::faturas);
    route.get("/cartoes/{id}/resumo", cartoes::resumo);

    // Categorias
    route.get("/categorias", categorias::index);

    // Compras
    route.post("/compras", compras::store);
    route.put("/compras/{id}", compras::update);
    route.delete("/compras/{id}", compras::destroy);
    route.put("/compras/{id}/arquivamento", compras::arquivamento);
    route.put("/compras/{id}/nome", compras::nome);

    // Faturas
    route.get("/faturas/{id}", faturas::show);
    route.put("/faturas/{id}", faturas::update);
    route.put("/faturas/{id}/pagamento", faturas::pagamento);

    // Parcelas / lançamentos
    route.get("/parcelas/{id}", parcelas::show);
    route.get("/parcelas/{id}/divisoes", parcelas::divisoes_index);
    route.post("/parcelas/{id}/divisoes", parcelas::divisoes_store);
    route.post("/parcelas/{id}/divisoes/igual", parcelas::divisoes_igual);

    // Divisões
    route.put("/divisoes/{id}", divisoes::update);
    route.delete("/divisoes/{id}", divisoes::destroy);
    route.put("/divisoes/{id}/recebimento", divisoes::recebimento);

    // Contas da casa (ocorrências do mês + importação)
    route.get("/contas", contas::index);
    route.post("/contas/importacao", contas::importacao);

    // Contas fixas (templates)
    route.get("/contas-fixas", contas_fixas::index);
    route.post("/contas-fixas", contas_fixas::store);
    route.put("/contas-fixas/{id}", contas_fixas::update);
    route.put("/contas-fixas/{id}/arquivamento", contas_fixas::arquivamento);

    // Contas mensais (ocorrências)
    route.put("/contas-mensais/{id}", contas_mensais::update);
    route.put("/contas-mensais/{id}/pagamento", contas_mensais::pagamento);
    route.get("/contas-mensais/{id}/divisoes", contas_mensais::divisoes_index);
    route.post("/contas-mensais/{id}/divisoes", contas_mensais::divisoes_store);
    route.post("/contas-mensais/{id}/divisoes/igual", contas_mensais::divisoes_igual);

    // Importação de fatura
    route.post("/importacoes", importacoes::store);
    route.get("/importadores", importadores::index);

    // Divisões de conta
    route.put("/divisoes-conta/{id}", divisoes_conta::update);
    route.delete("/divisoes-conta/{id}", divisoes_conta::destroy);
    route.put("/divisoes-conta/{id}/recebimento", divisoes_conta::recebimento);

    // Pessoas
    route.get("/pessoas", pessoas::index);
    route.post("/pessoas", pessoas::store);
    route.get("/pessoas/eu", pessoas::eu);
    route.get("/pessoas/resumo", pessoas::resumo);
    route.get("/pessoas/{id}/lancamentos", pessoas::lancamentos);
}

/// Rotina restrita de usuários (só admin).
fn usuarios_admin(route: &mut Router) {
    route.get("/usuarios", usuarios::index);
    route.post("/usuarios", usuarios::store);
    route.put("/usuarios/{id}", usuarios::update);
    route.put("/usuarios/{id}/ativacao", usuarios::ativacao);
}
