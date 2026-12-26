use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{cartoes, categorias, compras, divisoes, faturas, parcelas};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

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
}
