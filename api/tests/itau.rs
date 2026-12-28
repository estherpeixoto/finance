//! Porte de `tests/importadorItau.test.ts` (parser puro + fixture .xlsx sintética).

use app::domain::itau::{ler_planilha_itau, parse_itau, parse_valor_decimal, serial_para_data};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/itau-exemplo.xlsx");

fn bytes() -> Vec<u8> {
    std::fs::read(FIXTURE).expect("fixture itau-exemplo.xlsx")
}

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

#[test]
fn parse_valor_decimal_converte_centavos() {
    assert_eq!(parse_valor_decimal("463.15"), Some(46315));
    assert_eq!(parse_valor_decimal("-494.36"), Some(-49436));
    assert_eq!(parse_valor_decimal("0"), Some(0));
    assert_eq!(parse_valor_decimal("10"), Some(1000));
    assert_eq!(parse_valor_decimal("10.5"), Some(1050));
}

#[test]
fn parse_valor_decimal_arredonda_float_cru() {
    assert_eq!(parse_valor_decimal("463.149999999999"), Some(46315));
    assert_eq!(parse_valor_decimal("-31.210000000001"), Some(-3121));
}

#[test]
fn parse_valor_decimal_lixo_vira_none() {
    assert_eq!(parse_valor_decimal("abc"), None);
    assert_eq!(parse_valor_decimal(""), None);
}

#[test]
fn serial_para_data_converte() {
    assert_eq!(serial_para_data(46363.0).as_deref(), Some("2026-12-07"));
    assert_eq!(serial_para_data(46259.0).as_deref(), Some("2026-08-25"));
    assert_eq!(serial_para_data(46397.0).as_deref(), Some("2027-01-10"));
}

#[test]
fn serial_para_data_invalido() {
    assert_eq!(serial_para_data(0.0), None);
    assert_eq!(serial_para_data(f64::NAN), None);
}

#[test]
fn le_so_as_transacoes_com_parcela_e_valor_em_centavos() {
    let r = ler_planilha_itau(&bytes()).unwrap();
    assert_eq!(r.linhas.len(), 2);

    let parcelada = r.linhas.iter().find(|l| l.titulo_original.starts_with("LOJA EXEMPLO")).unwrap();
    assert_eq!(parcelada.titulo_base, "LOJA EXEMPLO * COMPRA SP");
    assert_eq!(parcelada.data_compra, "2026-08-25");
    assert_eq!(parcelada.valor_centavos, 46315);
    assert_eq!(parcelada.parcela_atual, 5);
    assert_eq!(parcelada.parcela_total, 6);

    let pgto = r.linhas.iter().find(|l| l.titulo_original == "Pagamento Boleto").unwrap();
    assert_eq!(pgto.valor_centavos, -49436);
    assert_eq!(pgto.data_compra, "2026-12-07");
    assert_eq!(pgto.parcela_atual, 1);
    assert_eq!(pgto.parcela_total, 1);
}

#[test]
fn detecta_o_vencimento_da_planilha() {
    assert_eq!(ler_planilha_itau(&bytes()).unwrap().vencimento_detectado.as_deref(), Some("2027-01-10"));
}

#[test]
fn nao_inclui_total_subtotal_cabecalho() {
    let r = ler_planilha_itau(&bytes()).unwrap();
    assert!(!r.linhas.iter().any(|l| l.titulo_original.to_lowercase().contains("subtotal")));
    let valores: Vec<i64> = r.linhas.iter().map(|l| l.valor_centavos).collect();
    assert_eq!(valores, vec![-49436, 46315]);
}

#[test]
fn parse_itau_aceita_base64() {
    let base64 = base64_encode(&bytes());
    let r = parse_itau(&base64).unwrap();
    assert_eq!(r.linhas.len(), 2);
    assert_eq!(r.vencimento_detectado.as_deref(), Some("2027-01-10"));
}
