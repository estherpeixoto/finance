//! Porte de `tests/importadorInter.test.ts` (parser puro, sem banco).
//!
//! Fixture SINTÉTICA (comerciantes e valores inventados): preserva a estrutura do
//! extrato do Inter — BOM, aspas em tudo, espaços repetidos, data DD/MM/YYYY, valor
//! "R$ x,yy", parcela na coluna "Tipo" e a linha "PAGAMENTO DE FATURA" (negativa).

use app::domain::importador::parse_inter;

const CSV: &str = "\u{feff}\"Data\",\"Lançamento\",\"Categoria\",\"Tipo\",\"Valor\"
\"22/12/2026\",\"LOJA ALFA\",\"COMPRAS\",\"Compra à vista\",\"R$ 10,00\"
\"20/12/2026\",\"MERCADO BETA           CIDADE X      BRA\",\"MERCADO\",\"Compra à vista\",\"R$ 25,00\"
\"07/12/2026\",\"PAGAMENTO DE FATURA\",\"OUTROS\",\"Compra à vista\",\"-R$ 300,00\"
\"07/12/2026\",\"SERVICO GAMA  SUB      CIDADE Y      BRA\",\"SERVICOS\",\"Compra à vista\",\"R$ 77,00\"
\"11/11/2026\",\"LOJA DELTA             CIDADE Z      BRA\",\"VESTUARIO\",\"Parcela 2/10\",\"R$ 120,00\"
\"01/11/2026\",\"PORTAL EPSILON         CIDADE W      BRA\",\"SERVICOS\",\"Parcela 2/3\",\"R$ 90,50\"";

#[test]
fn le_lancamentos_e_ignora_cabecalho_e_pagamento() {
    let r = parse_inter(CSV);
    assert_eq!(r.linhas.len(), 5);
    assert_eq!(r.ignoradas, 1); // "PAGAMENTO DE FATURA" (negativo)
}

#[test]
fn nao_importa_pagamento_de_fatura() {
    let r = parse_inter(CSV);
    assert!(!r.linhas.iter().any(|l| l.titulo_base.to_lowercase().contains("pagamento")));
}

#[test]
fn converte_data_valor_e_colapsa_espacos() {
    let r = parse_inter(CSV);
    let g = r.linhas.iter().find(|l| l.titulo_base.starts_with("SERVICO GAMA")).unwrap();
    assert_eq!(g.titulo_base, "SERVICO GAMA SUB CIDADE Y BRA");
    assert_eq!(g.valor_centavos, 7700);
    assert_eq!(g.data_compra, "2026-12-07");
    assert_eq!(g.parcela_atual, 1);
    assert_eq!(g.parcela_total, 1);
}

#[test]
fn le_parcela_da_coluna_tipo_e_inclui_no_titulo_original() {
    let r = parse_inter(CSV);
    let d = r.linhas.iter().find(|l| l.titulo_base.starts_with("LOJA DELTA")).unwrap();
    assert_eq!(d.parcela_atual, 2);
    assert_eq!(d.parcela_total, 10);
    assert_eq!(d.valor_centavos, 12000);
    assert_eq!(d.titulo_base, "LOJA DELTA CIDADE Z BRA");
    assert_eq!(d.titulo_original, "LOJA DELTA CIDADE Z BRA - Parcela 2/10");
}

#[test]
fn a_soma_dos_lancamentos_bate_sem_o_pagamento() {
    let r = parse_inter(CSV);
    let soma: i64 = r.linhas.iter().map(|l| l.valor_centavos).sum();
    assert_eq!(soma, 1000 + 2500 + 7700 + 12000 + 9050);
}
