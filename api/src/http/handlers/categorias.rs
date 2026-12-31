//! Handler do recurso categoria (espelha `server/api/categorias/index.get.ts`).

use laravel::db;
use laravel::prelude::*;

use crate::domain::registros::Categoria;

/// Lista as categorias (para as pills do formulário).
pub async fn index() -> laravel::Result<Json<Vec<Categoria>>> {
    let categorias =
        db::query!("SELECT id, nome FROM categoria ORDER BY id ASC").select_as::<Categoria>().await?;
    Ok(Json(categorias))
}
