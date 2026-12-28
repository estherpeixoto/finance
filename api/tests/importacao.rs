//! Porte de `tests/importacao.test.ts` (importar_lancamentos sobre o banco).

use app::domain::compra::arquivar_compra;
use app::domain::divisao::{criar_divisao, divisoes_da_parcela};
use app::domain::fatura::{lancamentos_da_fatura, obter_fatura_do_vencimento, total_fatura};
use app::domain::importacao::{DadosImportacao, importar_lancamentos};
use app::domain::importador::parse_nubank;
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn novo_uid() -> laravel::Result<i64> {
    Ok(User::factory().create().await?.id as i64)
}

#[derive(db::FromRow)]
struct Chave {
    importacao_chave: String,
}

const CSV: &str = "date,title,amount
2026-12-07,Economart - Parcela 2/2,\"293,53\"
2026-12-07,Shopee *Shopfavs - Parcela 2/12,\"64,57\"
2026-12-07,Loja do Elton - Parcela 5/5,\"800,00\"

1158,10";

async fn inserir_cartao(uid: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, 'Nubank', '#8a05be', 500000, 3, 14) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap())
}

async fn importar(cartao_id: i64) -> laravel::Result<app::domain::importacao::ResultadoImportacao> {
    importar_lancamentos(DadosImportacao {
        cartao_id,
        vencimento: "2027-01-14".to_string(),
        origem: "nubank".to_string(),
        linhas: parse_nubank(CSV).linhas,
    })
    .await
}

#[laravel::test]
async fn cria_um_lancamento_por_linha_na_fatura_do_vencimento(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    let r = importar(cartao).await?;
    assert_eq!(r.importados, 3);
    assert_eq!(r.duplicados, 0);

    let fatura = obter_fatura_do_vencimento(cartao, "2027-01-14").await?;
    assert_eq!(fatura.mes_referencia, "2027-01");
    assert_eq!(total_fatura(fatura.id).await?, 29353 + 6457 + 80000);

    let lancamentos = lancamentos_da_fatura(fatura.id, false).await?;
    assert_eq!(lancamentos.len(), 3);
    let shopee = lancamentos
        .iter()
        .find(|l| l.titulo_original.as_deref() == Some("Shopee *Shopfavs - Parcela 2/12"))
        .unwrap();
    assert_eq!(shopee.descricao, "Shopee *Shopfavs");
    assert_eq!(shopee.numero, 2);
    assert_eq!(shopee.num_parcelas, 12);
    assert_eq!(shopee.categoria, "Outros");

    // A chave de dedup precisa ser byte-idêntica à do Nitro/TS, senão reimportar duplica.
    let chave = db::query!(
        "SELECT importacao_chave FROM compra WHERE titulo_original = 'Shopee *Shopfavs - Parcela 2/12'"
    )
    .scalar::<String>()
    .await?
    .unwrap();
    assert_eq!(chave, "nubank|Shopee *Shopfavs - Parcela 2/12|6457|2026-12-07");
    Ok(())
}

#[laravel::test]
async fn reimportar_o_mesmo_extrato_nao_duplica(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    importar(cartao).await?;
    let segunda = importar(cartao).await?;
    assert_eq!(segunda.importados, 0);
    assert_eq!(segunda.duplicados, 3);

    let total = db::query!("SELECT count(*)::bigint FROM compra").scalar::<i64>().await?.unwrap();
    assert_eq!(total, 3);
    Ok(())
}

#[laravel::test]
async fn renomear_o_nome_fantasia_sobrevive_a_reimportacao(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    importar(cartao).await?;

    let alvo = db::query!(
        "SELECT id FROM compra WHERE titulo_original = 'Shopee *Shopfavs - Parcela 2/12'"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    db::query!("UPDATE compra SET descricao = 'Capinha do celular' WHERE id = {alvo}")
        .update()
        .await?;

    let segunda = importar(cartao).await?;
    assert_eq!(segunda.importados, 0);

    #[derive(db::FromRow)]
    struct Depois {
        descricao: String,
        titulo_original: Option<String>,
    }
    let depois =
        db::query!("SELECT descricao, titulo_original FROM compra WHERE id = {alvo}")
            .select_one_as::<Depois>()
            .await?
            .unwrap();
    assert_eq!(depois.descricao, "Capinha do celular");
    assert_eq!(depois.titulo_original.as_deref(), Some("Shopee *Shopfavs - Parcela 2/12"));
    Ok(())
}

#[laravel::test]
async fn reimportar_preserva_as_divisoes_de_uma_parcela(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    importar(cartao).await?;

    let fatura = obter_fatura_do_vencimento(cartao, "2027-01-14").await?;
    let economart = lancamentos_da_fatura(fatura.id, false)
        .await?
        .into_iter()
        .find(|l| l.descricao == "Economart")
        .unwrap();
    criar_divisao(uid, economart.parcela_id, None, Some("Amiga"), 10000).await?;

    let segunda = importar(cartao).await?;
    assert_eq!(segunda.importados, 0);

    let divisoes = divisoes_da_parcela(economart.parcela_id).await?;
    assert_eq!(divisoes.len(), 1);
    assert_eq!(divisoes[0].pessoa, "Amiga");
    assert_eq!(divisoes[0].valor_centavos, 10000);

    let depois = lancamentos_da_fatura(fatura.id, false)
        .await?
        .into_iter()
        .find(|l| l.descricao == "Economart")
        .unwrap();
    assert_eq!(depois.a_receber_centavos, 10000);
    Ok(())
}

#[laravel::test]
async fn inter_parcelas_seguintes_nao_colidem_na_dedup(app: Application) -> laravel::Result<()> {
    use app::domain::importador::parse_inter;
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    let cabecalho = "\"Data\",\"Lançamento\",\"Categoria\",\"Tipo\",\"Valor\"";
    let linha = |p: i64| {
        format!(
            "\"11/11/2026\",\"LOJA DELTA             CIDADE Z      BRA\",\"VESTUARIO\",\"Parcela {p}/10\",\"R$ 120,00\""
        )
    };

    let janeiro = parse_inter(&format!("{cabecalho}\n{}", linha(2))).linhas;
    let fevereiro = parse_inter(&format!("{cabecalho}\n{}", linha(3))).linhas;

    let r1 = importar_lancamentos(DadosImportacao {
        cartao_id: cartao,
        vencimento: "2027-01-14".to_string(),
        origem: "inter".to_string(),
        linhas: janeiro,
    })
    .await?;
    let r2 = importar_lancamentos(DadosImportacao {
        cartao_id: cartao,
        vencimento: "2027-02-14".to_string(),
        origem: "inter".to_string(),
        linhas: fevereiro,
    })
    .await?;

    assert_eq!((r1.importados, r1.duplicados), (1, 0));
    assert_eq!((r2.importados, r2.duplicados), (1, 0)); // não tratada como duplicada

    let total = db::query!("SELECT count(*)::bigint FROM compra").scalar::<i64>().await?.unwrap();
    assert_eq!(total, 2);

    // A parcela entra na chave do Inter (o título carrega o sufixo), byte-idêntica ao TS.
    let chaves: Vec<String> = db::query!(
        "SELECT importacao_chave FROM compra ORDER BY importacao_chave ASC"
    )
    .select_as::<Chave>()
    .await?
    .into_iter()
    .map(|c| c.importacao_chave)
    .collect();
    assert_eq!(
        chaves,
        vec![
            "inter|LOJA DELTA CIDADE Z BRA - Parcela 2/10|12000|2026-11-11".to_string(),
            "inter|LOJA DELTA CIDADE Z BRA - Parcela 3/10|12000|2026-11-11".to_string(),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn reimportar_nao_ressuscita_um_lancamento_arquivado(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    importar(cartao).await?;

    let fatura = obter_fatura_do_vencimento(cartao, "2027-01-14").await?;
    let alvo = db::query!(
        "SELECT id FROM compra WHERE titulo_original = 'Loja do Elton - Parcela 5/5'"
    )
    .scalar::<i64>()
    .await?
    .unwrap();
    arquivar_compra(alvo, true).await?;

    let total_com_arquivado = total_fatura(fatura.id).await?;
    assert_eq!(total_com_arquivado, 29353 + 6457); // 80000 do arquivado fora do total

    let segunda = importar(cartao).await?;
    assert_eq!(segunda.importados, 0);
    assert_eq!(segunda.duplicados, 3);

    let arquivada_em = db::query!("SELECT arquivada_em FROM compra WHERE id = {alvo}")
        .scalar::<String>()
        .await?;
    assert!(arquivada_em.is_some()); // continua arquivado
    assert_eq!(total_fatura(fatura.id).await?, total_com_arquivado);
    assert_eq!(lancamentos_da_fatura(fatura.id, false).await?.len(), 2);
    Ok(())
}
