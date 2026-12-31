use app::domain::conta_fixa::{
    contas_do_mes, data_vencimento_no_mes, status_conta_mensal, totais_do_mes,
};
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn novo_uid() -> laravel::Result<i64> {
    Ok(User::factory().create().await?.id as i64)
}

async fn inserir_cf(
    uid: i64,
    descricao: &str,
    valor: i64,
    dia: i64,
    arquivada_em: Option<&str>,
) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO conta_fixa (user_id, descricao, valor_padrao_centavos, dia_vencimento, arquivada_em) \
         VALUES ({uid}, {descricao}, {valor}, {dia}, {arquivada_em}) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .unwrap())
}

async fn contar_conta_mensal() -> laravel::Result<i64> {
    Ok(db::query!("SELECT count(*)::bigint FROM conta_mensal").scalar::<i64>().await?.unwrap())
}

#[test]
fn status_conta_mensal_deriva_do_paga_em_e_da_data() {
    assert_eq!(status_conta_mensal(&Some("2026-12-20".into()), "2026-12-10", "2026-12-22"), "paga");
    assert_eq!(status_conta_mensal(&None, "2026-12-20", "2026-12-22"), "vencida");
    assert_eq!(status_conta_mensal(&None, "2026-12-25", "2026-12-22"), "a vencer");
    assert_eq!(status_conta_mensal(&None, "2026-12-22", "2026-12-22"), "a vencer");
}

#[test]
fn data_vencimento_recorta_ao_ultimo_dia() {
    assert_eq!(data_vencimento_no_mes("2026-12", 10), "2026-12-10");
    assert_eq!(data_vencimento_no_mes("2026-02", 31), "2026-02-28");
}

#[laravel::test]
async fn materializa_a_ocorrencia_do_mes(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 20000, 20, None).await?;

    let contas = contas_do_mes(uid, "2026-12", "2026-12-22").await?;
    assert_eq!(contas.len(), 1);
    assert_eq!(contas[0].descricao, "Luz");
    assert_eq!(contas[0].valor_centavos, 20000);
    assert_eq!(contas[0].data_vencimento, "2026-12-20");
    assert_eq!(contas[0].status, "vencida"); // 20 < 22
    Ok(())
}

#[laravel::test]
async fn idempotente_e_preserva_o_valor_editado(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Água", 9000, 15, None).await?;

    let a = contas_do_mes(uid, "2026-12", "2026-12-01").await?;
    assert_eq!(a.len(), 1);
    let id = a[0].id;
    db::query!("UPDATE conta_mensal SET valor_centavos = 11500 WHERE id = {id}").update().await?;

    let b = contas_do_mes(uid, "2026-12", "2026-12-01").await?;
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].valor_centavos, 11500);
    assert_eq!(contar_conta_mensal().await?, 1);
    Ok(())
}

#[laravel::test]
async fn ignora_contas_arquivadas(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Ativa", 10000, 10, None).await?;
    inserir_cf(uid, "Pausada", 10000, 10, Some("2026-12-01")).await?;

    let contas = contas_do_mes(uid, "2026-12", "2026-12-22").await?;
    assert_eq!(contas.iter().map(|c| c.descricao.as_str()).collect::<Vec<_>>(), ["Ativa"]);
    Ok(())
}

#[laravel::test]
async fn ordena_por_data_de_vencimento(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Internet", 10000, 25, None).await?;
    inserir_cf(uid, "Condomínio", 10000, 5, None).await?;

    let contas = contas_do_mes(uid, "2026-12", "2026-12-01").await?;
    assert_eq!(
        contas.iter().map(|c| c.descricao.as_str()).collect::<Vec<_>>(),
        ["Condomínio", "Internet"]
    );
    Ok(())
}

#[laravel::test]
async fn mes_novo_gera_ocorrencia_independente(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Aluguel", 180000, 10, None).await?;

    contas_do_mes(uid, "2026-12", "2026-12-22").await?;
    let jan = contas_do_mes(uid, "2027-01", "2027-01-01").await?;
    assert_eq!(jan[0].data_vencimento, "2027-01-10");
    assert_eq!(contar_conta_mensal().await?, 2);
    Ok(())
}

#[laravel::test]
async fn mes_passado_nao_cria_retroativo(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Aluguel", 180000, 10, None).await?;

    let nov = contas_do_mes(uid, "2026-11", "2026-12-22").await?;
    assert!(nov.is_empty());
    assert_eq!(contar_conta_mensal().await?, 0);
    Ok(())
}

#[laravel::test]
async fn ocorrencia_existente_sobrevive_ao_arquivar(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    let cf = inserir_cf(uid, "Internet", 10000, 10, None).await?;
    contas_do_mes(uid, "2026-12", "2026-12-22").await?;

    db::query!("UPDATE conta_fixa SET arquivada_em = '2026-12-23' WHERE id = {cf}")
        .update()
        .await?;

    let dez = contas_do_mes(uid, "2026-12", "2026-12-24").await?;
    assert_eq!(dez.iter().map(|c| c.descricao.as_str()).collect::<Vec<_>>(), ["Internet"]);
    let jan = contas_do_mes(uid, "2027-01", "2026-12-24").await?;
    assert!(jan.is_empty());
    Ok(())
}

#[laravel::test]
async fn totais_do_mes_soma_total_pago_e_falta(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "A", 10000, 10, None).await?;
    inserir_cf(uid, "B", 25000, 20, None).await?;

    let contas = contas_do_mes(uid, "2026-12", "2026-12-01").await?;
    let primeiro = contas[0].id; // A (vence dia 10)
    db::query!("UPDATE conta_mensal SET paga_em = '2026-12-05' WHERE id = {primeiro}")
        .update()
        .await?;

    let t = totais_do_mes(&contas_do_mes(uid, "2026-12", "2026-12-01").await?);
    assert_eq!(t.total_centavos, 35000);
    assert_eq!(t.pago_centavos, 10000);
    assert_eq!(t.falta_centavos, 25000);
    Ok(())
}
