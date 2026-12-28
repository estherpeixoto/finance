use app::domain::importar_contas_fixas::{importar_contas_fixas, parse_contas_csv};
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

fn triplas(csv: &str) -> Vec<(String, i64, i64)> {
    parse_contas_csv(csv)
        .unwrap()
        .into_iter()
        .map(|l| (l.descricao, l.valor_padrao_centavos, l.dia_vencimento))
        .collect()
}

#[test]
fn le_descricao_valor_dia() {
    assert_eq!(
        triplas("Aluguel;1800,00;10\nLuz;210,00;20"),
        [("Aluguel".into(), 180000, 10), ("Luz".into(), 21000, 20)]
    );
}

#[test]
fn ignora_cabecalho_e_linhas_em_branco() {
    assert_eq!(
        triplas("descricao;valor;data_vencimento\n\nInternet;99,90;5\n\n"),
        [("Internet".into(), 9990, 5)]
    );
}

#[test]
fn aceita_milhar_data_completa_e_dd_mm() {
    assert_eq!(triplas("Aluguel;1.800,00;2026-12-25"), [("Aluguel".into(), 180000, 25)]);
    assert_eq!(triplas("Condomínio;450;15/12"), [("Condomínio".into(), 45000, 15)]);
}

#[test]
fn erro_em_linha_malformada() {
    assert!(parse_contas_csv("Aluguel;abc;10").is_err());
    assert!(parse_contas_csv("Aluguel;1800,00;99").is_err()); // dia fora de 1–31
    assert!(parse_contas_csv("Aluguel;1800,00").is_err()); // sem 3 colunas
    assert!(parse_contas_csv("Aluguel;0,00;10").is_err()); // valor <= 0
}

#[laravel::test]
async fn cria_templates_novos(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = User::factory().create().await?.id as i64;
    let linhas = parse_contas_csv("Aluguel;1800,00;10\nLuz;210,00;20").unwrap();
    let r = importar_contas_fixas(uid, &linhas).await?;
    assert_eq!((r.novas, r.atualizadas, r.total), (2, 0, 2));
    assert_eq!(
        db::query!("SELECT count(*)::bigint FROM conta_fixa").scalar::<i64>().await?.unwrap(),
        2
    );
    Ok(())
}

#[laravel::test]
async fn reimportar_atualiza_o_template(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = User::factory().create().await?.id as i64;
    importar_contas_fixas(uid, &parse_contas_csv("Aluguel;1800,00;10").unwrap()).await?;
    let r = importar_contas_fixas(uid, &parse_contas_csv("Aluguel;1850,00;12").unwrap()).await?;
    assert_eq!((r.novas, r.atualizadas, r.total), (0, 1, 1));

    let qtd = db::query!("SELECT count(*)::bigint FROM conta_fixa WHERE descricao = 'Aluguel'")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(qtd, 1);
    let valor =
        db::query!("SELECT valor_padrao_centavos FROM conta_fixa WHERE descricao = 'Aluguel'")
            .scalar::<i64>()
            .await?
            .unwrap();
    assert_eq!(valor, 185000);
    let dia = db::query!("SELECT dia_vencimento FROM conta_fixa WHERE descricao = 'Aluguel'")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert_eq!(dia, 12);
    Ok(())
}
