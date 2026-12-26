use app::domain::datas::{
    hoje_em_sao_paulo, mes_seguinte, proxima_ocorrencia_do_dia, ultimo_dia_do_mes,
};
use laravel::testing::prelude::*;

#[test]
fn ultimo_dia_do_mes_trata_28_29_30_31() {
    assert_eq!(ultimo_dia_do_mes(2026, 2), 28);
    assert_eq!(ultimo_dia_do_mes(2028, 2), 29);
    assert_eq!(ultimo_dia_do_mes(2026, 4), 30);
    assert_eq!(ultimo_dia_do_mes(2026, 1), 31);
    assert_eq!(ultimo_dia_do_mes(2026, 12), 31);
}

#[test]
fn proxima_ocorrencia_mesmo_mes_quando_nao_passou() {
    assert_eq!(proxima_ocorrencia_do_dia(25, "2026-11-20", true), "2026-11-25");
}

#[test]
fn proxima_ocorrencia_pula_quando_ja_passou() {
    assert_eq!(proxima_ocorrencia_do_dia(15, "2026-11-20", true), "2026-12-15");
}

#[test]
fn proxima_ocorrencia_inclusive_vs_exclusive() {
    assert_eq!(proxima_ocorrencia_do_dia(15, "2026-11-15", true), "2026-11-15");
    assert_eq!(proxima_ocorrencia_do_dia(15, "2026-11-15", false), "2026-12-15");
}

#[test]
fn proxima_ocorrencia_dia_inexistente_vira_ultimo_dia() {
    assert_eq!(proxima_ocorrencia_do_dia(31, "2026-02-01", true), "2026-02-28");
    assert_eq!(proxima_ocorrencia_do_dia(31, "2028-02-01", true), "2028-02-29");
    assert_eq!(proxima_ocorrencia_do_dia(31, "2026-04-01", true), "2026-04-30");
}

#[test]
fn proxima_ocorrencia_virada_de_ano() {
    assert_eq!(proxima_ocorrencia_do_dia(15, "2026-12-20", true), "2027-01-15");
    assert_eq!(proxima_ocorrencia_do_dia(5, "2026-12-31", true), "2027-01-05");
}

#[test]
fn mes_seguinte_avanca_e_vira_o_ano() {
    assert_eq!(mes_seguinte("2026-01"), "2026-02");
    assert_eq!(mes_seguinte("2026-09"), "2026-10");
    assert_eq!(mes_seguinte("2026-12"), "2027-01");
}

#[laravel::test]
fn hoje_em_sao_paulo_devolve_data(_app: Application) -> laravel::Result<()> {
    let hoje = hoje_em_sao_paulo()?;
    assert_eq!(hoje.len(), 10);
    assert_eq!(&hoje[4..5], "-");
    assert_eq!(&hoje[7..8], "-");
    Ok(())
}
