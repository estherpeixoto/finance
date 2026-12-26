use app::domain::compra::{arquivar_compra, criar_compra};
use app::domain::conta_fixa::contas_do_mes;
use app::domain::divisao::{criar_divisao, totais_por_pessoa};
use app::domain::divisao_conta::{criar_divisao_conta, totais_por_pessoa_contas};
use app::domain::fatura::fatura_aberta;
use app::domain::meu_resumo::meu_resumo;
use app::domain::validacao::DadosCompra;
use laravel::db;
use laravel::testing::prelude::*;

const MES: &str = "2026-12";

async fn inserir_cartao() -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO cartao (nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ('Cartão Teste', '#000000', 1000000, 1, 10) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap())
}

async fn inserir_categoria(nome: &str) -> laravel::Result<i64> {
    Ok(db::query!("INSERT INTO categoria (nome) VALUES ({nome}) RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap())
}

async fn inserir_pessoa(nome: &str) -> laravel::Result<i64> {
    Ok(db::query!("INSERT INTO pessoa (nome) VALUES ({nome}) RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap())
}

/// Cria uma compra 1x na fatura e devolve (compra_id, parcela_id).
async fn compra_na_fatura(
    cat: i64,
    fatura_id: i64,
    descricao: &str,
    valor: i64,
) -> laravel::Result<(i64, i64)> {
    let dados = DadosCompra {
        descricao: descricao.into(),
        categoria_id: cat,
        valor_total_centavos: valor,
        num_parcelas: 1,
        fatura_id,
        data_compra: None,
    };
    let compra = criar_compra(&dados).await?;
    let parcela_id = db::query!("SELECT id FROM parcela WHERE compra_id = {compra.id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    Ok((compra.id, parcela_id))
}

#[laravel::test]
async fn soma_devo_menos_a_receber(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let cartao = inserir_cartao().await?;
    let cat = inserir_categoria("Outros").await?;
    let x = inserir_pessoa("X").await?;

    // Novembro PAGA: C dividida (fora do devo; o a receber dela conta).
    let nov = fatura_aberta(cartao, "2026-11-01").await?;
    let (_c, c_parcela) = compra_na_fatura(cat, nov.id, "C", 7000).await?;
    criar_divisao(c_parcela, Some(x), None, 3000).await?;
    db::query!("UPDATE fatura SET paga_em = '2026-11-15' WHERE id = {nov.id}").update().await?;

    // Dezembro (não paga): A dividida, B não dividida.
    let dez = fatura_aberta(cartao, "2026-12-01").await?;
    assert_ne!(dez.id, nov.id);
    let (_a, a_parcela) = compra_na_fatura(cat, dez.id, "A", 10000).await?;
    criar_divisao(a_parcela, Some(x), None, 4000).await?;
    compra_na_fatura(cat, dez.id, "B", 5000).await?;

    // Compra arquivada: fora do devo E do a receber.
    let (d_compra, d_parcela) = compra_na_fatura(cat, dez.id, "D", 9000).await?;
    criar_divisao(d_parcela, Some(x), None, 9000).await?;
    arquivar_compra(d_compra, true).await?;

    // Contas: dez + jan entram; fev (+2) não.
    db::query!("INSERT INTO conta_fixa (descricao, valor_padrao_centavos, dia_vencimento) \
                VALUES ('Luz', 20000, 20)")
        .insert()
        .await?;
    let luz_dez = contas_do_mes("2026-12", "2026-12-01").await?[0].id;
    criar_divisao_conta(luz_dez, Some(x), None, 8000).await?;
    contas_do_mes("2027-01", "2027-01-01").await?;
    contas_do_mes("2027-02", "2027-02-01").await?;

    let r = meu_resumo(MES).await?;
    assert_eq!(r.devo_centavos, 55000); // A 10000 + B 5000 + dez 20000 + jan 20000
    assert_eq!(r.a_receber_centavos, 23000); // A 4000 + C 3000 + dez 8000 + jan 8000
    assert_eq!(r.liquido_centavos, 32000);

    let a_pessoas: i64 = totais_por_pessoa().await?.iter().map(|t| t.a_receber_centavos).sum::<i64>()
        + totais_por_pessoa_contas(MES).await?.iter().map(|t| t.a_receber_centavos).sum::<i64>();
    assert_eq!(r.a_receber_centavos, a_pessoas);
    Ok(())
}

#[laravel::test]
async fn sem_lancamentos_tudo_zero(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let r = meu_resumo(MES).await?;
    assert_eq!((r.devo_centavos, r.a_receber_centavos, r.liquido_centavos), (0, 0, 0));
    Ok(())
}
