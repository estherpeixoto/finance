//! Smoke HTTP dos endpoints de importação (`/api/importadores`, `/api/importacoes`).

use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

const CSV: &str = "date,title,amount
2026-12-07,Economart - Parcela 2/2,\"293,53\"
2026-12-07,Shopee *Shopfavs - Parcela 2/12,\"64,57\"";

fn base64_encode(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18 & 63) as usize] as char);
        out.push(T[(n >> 12 & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6 & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

async fn inserir_cartao(uid: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, 'Nubank', '#8a05be', 500000, 3, 14) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap())
}

#[laravel::test]
async fn lista_bancos_suportados(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/api/importadores")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(3)
        .assert_json_fragment(json!({ "id": "nubank", "nome": "Nubank", "binario": false }))
        .assert_json_fragment(json!({ "id": "itau", "nome": "Itaú", "binario": true }));
    Ok(())
}

#[laravel::test]
async fn importa_csv_e_depois_deduplica(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let cartao = inserir_cartao(user.id as i64).await?;

    app.post("/api/importacoes")
        .acting_as(&user)
        .json(json!({
            "origem": "nubank",
            "cartaoId": cartao,
            "conteudo": CSV,
            "vencimento": "2027-01-14",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "importados": 2, "duplicados": 0, "ignoradas": 0, "total": 2 }));

    // Reimportar o mesmo extrato não duplica.
    app.post("/api/importacoes")
        .acting_as(&user)
        .json(json!({
            "origem": "nubank",
            "cartaoId": cartao,
            "conteudo": CSV,
            "vencimento": "2027-01-14",
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "importados": 0, "duplicados": 2 }));
    Ok(())
}

#[laravel::test]
async fn importa_xlsx_itau_com_vencimento_detectado(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let cartao = inserir_cartao(user.id as i64).await?;
    let bytes =
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/itau-exemplo.xlsx"))
            .unwrap();

    // Sem `vencimento` no corpo: a planilha do Itaú o traz (binário em base64).
    app.post("/api/importacoes")
        .acting_as(&user)
        .json(json!({ "origem": "itau", "cartaoId": cartao, "conteudo": base64_encode(&bytes) }))
        .await
        .assert_ok()
        .assert_json(json!({
            "importados": 2, "duplicados": 0, "ignoradas": 0, "total": 2, "vencimento": "2027-01-10",
        }));
    Ok(())
}

#[laravel::test]
async fn rejeita_banco_desconhecido_e_arquivo_vazio(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let cartao = inserir_cartao(user.id as i64).await?;

    app.post("/api/importacoes")
        .acting_as(&user)
        .json(json!({ "origem": "bradesco", "cartaoId": cartao, "conteudo": CSV }))
        .await
        .assert_status(400)
        .assert_json_path("message", "Banco não suportado");

    app.post("/api/importacoes")
        .acting_as(&user)
        .json(json!({ "origem": "nubank", "cartaoId": cartao, "conteudo": "   " }))
        .await
        .assert_status(400)
        .assert_json_path("message", "Arquivo vazio");
    Ok(())
}
