//! Porte de `tests/importadorNubank.test.ts` (parser puro, sem banco).

use app::domain::importador::{parse_nubank, parse_valor_br};

// Trecho fiel ao CSV de exemplo (fatura Nubank), com cabeçalho, linha em branco e a
// última linha (total somado à mão).
const CSV: &str = "date,title,amount
2026-12-07,Economart - Parcela 2/2,\"293,53\"
2026-12-07,Limite convertido em saldo na sua conta do Nubank - 2/6,\"420,99\"
2026-12-07,Shopee *Shopfavs - Parcela 2/12,\"64,57\"
2026-12-07,Ec *Pichauinforma - Parcela 2/12,\"81,25\"
2026-12-07,Pet Love*Or10949953968 - Parcela 2/2,\"93,36\"
2026-12-07,Chilli Beans - Parcela 2/3,\"146,66\"
2026-12-07,Petsupermark*Clube Qg5 - Parcela 2/12,\"10,99\"
2026-12-07,Clínica de Estética da Thaís - Parcela 5/12,\"225,00\"
2026-12-07,Evo*Veterinaria S - Parcela 4/6,\"183,83\"
2026-12-07,Pagamento*Veterinaria - Parcela 4/6,\"204,58\"
2026-12-07,Amazon - Parcela 4/12,\"108,25\"
2026-12-07,Loja do Elton - Parcela 5/5,\"800,00\"
2026-12-07,Nova Itapemirim - Parcela 5/6,\"63,76\"
2026-12-07,Amazonmktplc*Drivenewc - Parcela 5/12,\"108,25\"
2026-12-07,Paradise Boutique - Parcela 6/7,\"125,86\"
2026-12-07,Ribeilar - Parcela 5/10,\"103,60\"

3034,48";

#[test]
fn parse_valor_br_converte_pt_br_para_centavos() {
    assert_eq!(parse_valor_br("293,53"), Some(29353));
    assert_eq!(parse_valor_br("10,99"), Some(1099));
    assert_eq!(parse_valor_br("800,00"), Some(80000));
    assert_eq!(parse_valor_br("1.234,56"), Some(123456));
    assert_eq!(parse_valor_br("1.000"), Some(100000));
}

#[test]
fn parse_valor_br_rejeita_texto_invalido() {
    assert_eq!(parse_valor_br("abc"), None);
    assert_eq!(parse_valor_br(""), None);
}

#[test]
fn le_16_linhas_e_ignora_cabecalho_branco_e_total() {
    let r = parse_nubank(CSV);
    assert_eq!(r.linhas.len(), 16);
    assert_eq!(r.ignoradas, 1); // a linha "3034,48"
}

#[test]
fn separa_titulo_original_base_e_parcela() {
    let r = parse_nubank(CSV);
    let shopee = r.linhas.iter().find(|l| l.titulo_original.starts_with("Shopee")).unwrap();
    assert_eq!(shopee.titulo_original, "Shopee *Shopfavs - Parcela 2/12");
    assert_eq!(shopee.titulo_base, "Shopee *Shopfavs");
    assert_eq!(shopee.parcela_atual, 2);
    assert_eq!(shopee.parcela_total, 12);
    assert_eq!(shopee.valor_centavos, 6457);
    assert_eq!(shopee.data_compra, "2026-12-07");
}

#[test]
fn a_soma_das_parcelas_bate_com_o_total() {
    let r = parse_nubank(CSV);
    let soma: i64 = r.linhas.iter().map(|l| l.valor_centavos).sum();
    assert_eq!(soma, 303448);
}

#[test]
fn titulo_sem_sufixo_de_parcela_vira_1_1() {
    let r = parse_nubank("date,title,amount\n2026-12-07,Padaria,\"12,50\"");
    let l = &r.linhas[0];
    assert_eq!(l.titulo_base, "Padaria");
    assert_eq!(l.parcela_atual, 1);
    assert_eq!(l.parcela_total, 1);
}
