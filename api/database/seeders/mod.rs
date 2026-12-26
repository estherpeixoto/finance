use laravel::db;
use laravel::db::seeder;

/// Categorias fixas (espelha `server/db/seed.ts`). Idempotente: apoia-se no índice
/// único de `categoria.nome` + `ON CONFLICT DO NOTHING`, então rodar de novo não duplica.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    for nome in ["Alimentação", "Transporte", "Casa", "Lazer", "Saúde", "Outros"] {
        db::query!("INSERT INTO categoria (nome) VALUES ({nome}) ON CONFLICT DO NOTHING")
            .insert()
            .await?;
    }
    Ok(())
}
