use app::domain::conta_fixa::contas_do_mes;
use app::domain::divisao_conta::{
    atualizar_divisao_conta, criar_divisao_conta, divisoes_da_conta, dividir_igual_conta,
    marcar_recebido_conta, reescalar_divisao_ao_mudar_valor, resumo_divisao_conta,
    totais_por_pessoa_contas,
};
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

async fn novo_uid() -> laravel::Result<i64> {
    Ok(User::factory().create().await?.id as i64)
}

async fn inserir_cf(uid: i64, descricao: &str, valor: i64, dia: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO conta_fixa (user_id, descricao, valor_padrao_centavos, dia_vencimento) \
         VALUES ({uid}, {descricao}, {valor}, {dia}) RETURNING id"
    )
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

async fn valores(conta_mensal_id: i64) -> laravel::Result<Vec<i64>> {
    Ok(divisoes_da_conta(conta_mensal_id).await?.into_iter().map(|d| d.valor_centavos).collect())
}

#[laravel::test]
async fn cria_divisao_e_resume(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 20000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    criar_divisao_conta(uid, luz, Some(fulano), None, 8000).await?;
    let r = resumo_divisao_conta(luz).await?;
    assert_eq!(r.valor_centavos, 20000);
    assert_eq!(r.dividido_centavos, 8000);
    assert_eq!(r.a_receber_centavos, 8000);
    assert_eq!(r.sua_parte_centavos, 12000);
    Ok(())
}

#[laravel::test]
async fn recusa_soma_maior_que_a_conta(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 20000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    criar_divisao_conta(uid, luz, Some(fulano), None, 8000).await?;
    assert!(criar_divisao_conta(uid, luz, None, Some("Beltrano"), 13000).await.is_err());
    Ok(())
}

#[laravel::test]
async fn divide_igual_incluindo_minha_parte(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 20000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    let itens = dividir_igual_conta(uid, luz, &[fulano], true).await?;
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].valor_centavos, 10000);
    assert_eq!(resumo_divisao_conta(luz).await?.sua_parte_centavos, 10000);
    Ok(())
}

#[laravel::test]
async fn reescala_na_proporcao_ao_mudar_valor(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 20000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;
    criar_divisao_conta(uid, luz, Some(fulano), None, 10000).await?; // 50%

    reescalar_divisao_ao_mudar_valor(luz, 20000, 30000).await?;
    assert_eq!(valores(luz).await?, [15000]); // 50% de 30000
    Ok(())
}

#[laravel::test]
async fn carry_forward_herda_divisao_reescalada(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 21000, 20).await?;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    let dez = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    db::query!("UPDATE conta_mensal SET valor_centavos = 20000 WHERE id = {dez}").update().await?;
    criar_divisao_conta(uid, dez, Some(fulano), None, 10000).await?; // 50% de 20000

    let jan = contas_do_mes(uid, "2027-01", "2026-12-01").await?;
    assert_eq!(valores(jan[0].id).await?, [10500]); // 50% de 21000
    assert_eq!(jan[0].a_receber_centavos, 10500);
    assert_eq!(jan[0].sua_parte_centavos, 10500);
    Ok(())
}

#[laravel::test]
async fn propaga_para_mes_seguinte_nao_pago(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Net", 10000, 10).await?;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    let dez = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let jan = contas_do_mes(uid, "2027-01", "2026-12-01").await?[0].id;

    dividir_igual_conta(uid, dez, &[fulano], true).await?; // Fulano 5000
    assert_eq!(valores(jan).await?, [5000]); // propagou

    // Janeiro pago: alterar dezembro não reescreve mais janeiro.
    db::query!("UPDATE conta_mensal SET paga_em = '2027-01-05' WHERE id = {jan}").update().await?;
    let dez_fulano = divisoes_da_conta(dez).await?[0].id;
    atualizar_divisao_conta(dez_fulano, 3000).await?;
    assert_eq!(valores(jan).await?, [5000]); // intacto
    Ok(())
}

#[laravel::test]
async fn nao_reescreve_mes_com_parte_recebida(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Net", 10000, 10).await?;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    let dez = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let jan = contas_do_mes(uid, "2027-01", "2026-12-01").await?[0].id;
    dividir_igual_conta(uid, dez, &[fulano], true).await?;

    marcar_recebido_conta(divisoes_da_conta(jan).await?[0].id, true).await?;
    let dez_fulano = divisoes_da_conta(dez).await?[0].id;
    atualizar_divisao_conta(dez_fulano, 2000).await?;
    assert_eq!(valores(jan).await?, [5000]); // intacto
    Ok(())
}

#[laravel::test]
async fn congela_partes_recebidas_ao_mudar_valor(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 21000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;
    criar_divisao_conta(uid, luz, Some(fulano), None, 10500).await?;
    marcar_recebido_conta(divisoes_da_conta(luz).await?[0].id, true).await?;

    reescalar_divisao_ao_mudar_valor(luz, 21000, 30000).await?;
    let d = &divisoes_da_conta(luz).await?[0];
    assert_eq!(d.valor_centavos, 10500); // congelado
    assert_eq!(d.status, "recebido");
    Ok(())
}

#[laravel::test]
async fn recusa_valor_que_nao_cobre_recebidas(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Luz", 21000, 20).await?;
    let luz = contas_do_mes(uid, "2026-12", "2026-12-01").await?[0].id;
    let fulano = inserir_pessoa(uid, "Fulano").await?;
    criar_divisao_conta(uid, luz, Some(fulano), None, 10500).await?;
    marcar_recebido_conta(divisoes_da_conta(luz).await?[0].id, true).await?;

    assert!(reescalar_divisao_ao_mudar_valor(luz, 21000, 5000).await.is_err());
    Ok(())
}

#[laravel::test]
async fn a_receber_inclui_mes_seguinte_mas_nao_mais2(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let uid = novo_uid().await?;
    inserir_cf(uid, "Net", 10000, 10).await?;
    let fulano = inserir_pessoa(uid, "Fulano").await?;

    let dez = contas_do_mes(uid, "2026-12", "2026-12-15").await?[0].id;
    dividir_igual_conta(uid, dez, &[fulano], true).await?; // 5000
    contas_do_mes(uid, "2027-01", "2026-12-15").await?; // mês seguinte → conta
    contas_do_mes(uid, "2027-02", "2026-12-15").await?; // +2 → não conta

    let t = totais_por_pessoa_contas(uid, "2026-12").await?;
    let f = t.iter().find(|x| x.pessoa_id == fulano).unwrap();
    assert_eq!(f.a_receber_centavos, 10000); // dez + jan
    Ok(())
}
