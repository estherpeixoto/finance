use app::domain::rateio::{ratear, reescalar_partes};

#[test]
fn ratear_divide_exato() {
    assert_eq!(ratear(30000, 3), vec![10000, 10000, 10000]);
}

#[test]
fn ratear_resto_na_primeira() {
    let partes = ratear(29353, 3);
    assert_eq!(partes, vec![9785, 9784, 9784]);
    assert_eq!(partes.iter().sum::<i64>(), 29353);
}

#[test]
fn ratear_n1_devolve_total() {
    assert_eq!(ratear(293, 1), vec![293]);
}

#[test]
fn ratear_total_zero() {
    assert_eq!(ratear(0, 4), vec![0, 0, 0, 0]);
}

#[test]
#[should_panic]
fn ratear_recusa_n_menor_que_1() {
    ratear(100, 0);
}

#[test]
fn reescalar_mantem_proporcoes() {
    assert_eq!(reescalar_partes(&[10000, 5000], 20000, 30000), vec![15000, 7500]);
}

#[test]
fn reescalar_fecha_centavos_no_maior_resto() {
    let r = reescalar_partes(&[10500, 10500], 21000, 28701);
    assert_eq!(r, vec![14351, 14350]);
    assert_eq!(r.iter().sum::<i64>(), 28701);
}

#[test]
fn reescalar_total_nunca_ultrapassa_novo_valor() {
    let r = reescalar_partes(&[10000, 5000], 20000, 10000);
    assert!(r.iter().sum::<i64>() <= 10000);
    assert_eq!(r, vec![5000, 2500]);
}

#[test]
fn reescalar_valor_ref_zero_zera_as_partes() {
    assert_eq!(reescalar_partes(&[100, 200], 0, 5000), vec![0, 0]);
}
