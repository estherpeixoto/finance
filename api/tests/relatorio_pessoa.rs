use app::domain::compra::{arquivar_compra, criar_compra};
use app::domain::conta_fixa::contas_do_mes;
use app::domain::divisao::{criar_divisao, marcar_recebido, totais_por_pessoa};
use app::domain::divisao_conta::{criar_divisao_conta, totais_por_pessoa_contas};
use app::domain::fatura::fatura_aberta;
use app::domain::relatorio_pessoa::relatorio_da_pessoa;
use app::domain::validacao::DadosCompra;
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

const MES: &str = "2026-12";

async fn novo_uid() -> laravel::Result<i64> {
    Ok(User::factory().create().await?.id as i64)
}

async fn inserir_cartao(uid: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO cartao (user_id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento) \
         VALUES ({uid}, 'Cartão Teste', '#000000', 1000000, 1, 10) RETURNING id"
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

async fn inserir_pessoa(uid: i64, nome: &str) -> laravel::Result<i64> {
    Ok(db::query!("INSERT INTO pessoa (user_id, nome) VALUES ({uid}, {nome}) RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap())
}

/// Compra 1x na fatura do `hoje`, dividida com a pessoa. Devolve (compra_id, divisao_id).
#[allow(clippy::too_many_arguments)]
async fn dividir_compra(
    uid: i64,
    cartao: i64,
    cat: i64,
    hoje: &str,
    descricao: &str,
    valor_total: i64,
    pessoa: i64,
    valor: i64,
) -> laravel::Result<(i64, i64)> {
    let fatura = fatura_aberta(cartao, hoje).await?;
    let dados = DadosCompra {
        descricao: descricao.into(),
        categoria_id: cat,
        valor_total_centavos: valor_total,
        num_parcelas: 1,
        fatura_id: fatura.id,
        data_compra: None,
    };
    let compra = criar_compra(&dados).await?;
    let parcela_id = db::query!("SELECT id FROM parcela WHERE compra_id = {compra.id}")
        .scalar::<i64>()
        .await?
        .unwrap();
    let divisao = criar_divisao(uid, parcela_id, Some(pessoa), None, valor).await?;
    Ok((compra.id, divisao.id))
}

#[laravel::test]
async fn pessoa_inexistente_aborta_404(app: Application) -> laravel::Result<()> {
    let _ = &app;
    assert!(relatorio_da_pessoa(999999, MES).await.is_err());
    Ok(())
}

#[laravel::test]
async fn total_bate_com_as_funcoes_de_total_e_so_itens_em_aberto(
    app: Application,
) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cartao = inserir_cartao(uid).await?;
    let cat = inserir_categoria("Outros").await?;
    let maria = inserir_pessoa(uid, "Maria").await?;
    let joao = inserir_pessoa(uid, "João").await?;

    // (1) incluído: fatura do mês atual, em aberto.
    dividir_compra(uid, cartao, cat, "2026-12-01", "Jantar", 20000, maria, 10000).await?;
    // (2) excluído: divisão recebida.
    let (_c, recebida) = dividir_compra(uid, cartao, cat, "2026-12-01", "Uber pago", 9000, maria, 5000).await?;
    marcar_recebido(recebida, true).await?;
    // (3) excluído: compra arquivada.
    let (arq, _d) = dividir_compra(uid, cartao, cat, "2026-12-01", "Estorno", 7000, maria, 7000).await?;
    arquivar_compra(arq, true).await?;
    // (4) incluído: fatura de mês futuro.
    dividir_compra(uid, cartao, cat, "2027-03-01", "Passagem", 6000, maria, 3000).await?;

    // (5) incluído: conta da casa do mês atual.
    db::query!("INSERT INTO conta_fixa (user_id, descricao, valor_padrao_centavos, dia_vencimento) \
                VALUES ({uid}, 'Luz', 20000, 20)")
        .insert()
        .await?;
    let luz_dez = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    criar_divisao_conta(uid, luz_dez, Some(maria), None, 8000).await?;
    // (6) incluído (mês seguinte): carry-forward copia a divisão.
    contas_do_mes(uid, "2027-01", "2027-01-01").await?;
    // (7) excluído (+2).
    contas_do_mes(uid, "2027-02", "2027-02-01").await?;
    // (8) outra pessoa.
    dividir_compra(uid, cartao, cat, "2026-12-01", "Coisa do João", 5000, joao, 2500).await?;

    let rel = relatorio_da_pessoa(maria, MES).await?;
    assert_eq!(rel.total_centavos, 29000); // 10000 + 3000 + 8000 + 8000

    let total_cartao =
        totais_por_pessoa(uid).await?.into_iter().find(|t| t.pessoa_id == maria).unwrap().a_receber_centavos;
    let total_conta = totais_por_pessoa_contas(uid, MES)
        .await?
        .into_iter()
        .find(|t| t.pessoa_id == maria)
        .unwrap()
        .a_receber_centavos;
    assert_eq!(rel.total_centavos, total_cartao + total_conta);

    assert_eq!(
        rel.grupos.iter().map(|g| g.mes_referencia.as_str()).collect::<Vec<_>>(),
        ["2026-12", "2027-01", "2027-03"]
    );
    let dez = rel.grupos.iter().find(|g| g.mes_referencia == "2026-12").unwrap();
    assert_eq!(dez.subtotal_centavos, 18000);
    assert_eq!(
        rel.grupos.iter().find(|g| g.mes_referencia == "2027-01").unwrap().subtotal_centavos,
        8000
    );
    assert_eq!(
        rel.grupos.iter().find(|g| g.mes_referencia == "2027-03").unwrap().subtotal_centavos,
        3000
    );

    let descricoes: Vec<&str> =
        rel.grupos.iter().flat_map(|g| g.itens.iter().map(|i| i.descricao.as_str())).collect();
    assert!(descricoes.contains(&"Jantar"));
    assert!(descricoes.contains(&"Passagem"));
    assert!(descricoes.contains(&"Luz"));
    assert!(!descricoes.contains(&"Uber pago"));
    assert!(!descricoes.contains(&"Estorno"));
    assert!(!descricoes.contains(&"Coisa do João"));
    assert_eq!(descricoes.iter().filter(|d| **d == "Luz").count(), 2);

    let jantar = dez.itens.iter().find(|i| i.descricao == "Jantar").unwrap();
    assert_eq!(jantar.origem, "cartao");
    assert_eq!(jantar.cartao.as_deref(), Some("Cartão Teste"));
    assert_eq!(jantar.numero, Some(1));
    assert_eq!(jantar.num_parcelas, Some(1));
    assert_eq!(jantar.valor_centavos, 10000);

    let luz = dez.itens.iter().find(|i| i.descricao == "Luz").unwrap();
    assert_eq!(luz.origem, "conta");
    assert_eq!(luz.cartao, None);
    assert_eq!(luz.numero, None);
    assert_eq!(luz.num_parcelas, None);
    assert_eq!(luz.valor_centavos, 8000);
    Ok(())
}
