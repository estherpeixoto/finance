use app::domain::validacao::{
    cabe_na_parcela, validar_dados_cartao, validar_dados_compra, validar_dados_conta_fixa,
    validar_dados_divisao, validar_datas_fatura,
};
use serde_json::json;

#[test]
fn cartao_valido_e_erros() {
    let ok = validar_dados_cartao(&json!({
        "nome": "  Nubank  ", "cor": "#8a05be",
        "limiteCentavos": 0, "diaFechamento": 3, "diaVencimento": 10
    }))
    .unwrap();
    assert_eq!(ok.nome, "Nubank");
    assert_eq!(ok.limite_centavos, 0);

    assert_eq!(validar_dados_cartao(&json!({})).unwrap_err(), "Nome é obrigatório");
    assert_eq!(
        validar_dados_cartao(&json!({ "nome": "X", "cor": "azul" })).unwrap_err(),
        "Cor deve ser um hex #RRGGBB"
    );
    assert_eq!(
        validar_dados_cartao(&json!({ "nome": "X", "cor": "#8a05be", "limiteCentavos": -1 }))
            .unwrap_err(),
        "Limite deve ser um inteiro em centavos ≥ 0"
    );
    assert_eq!(
        validar_dados_cartao(
            &json!({ "nome": "X", "cor": "#8a05be", "limiteCentavos": 1, "diaFechamento": 32 })
        )
        .unwrap_err(),
        "Dia de fechamento deve ser inteiro de 1 a 31"
    );
}

#[test]
fn compra_valida_e_erros() {
    let ok = validar_dados_compra(&json!({
        "descricao": " Mercado ", "categoriaId": 2, "valorTotalCentavos": 5000,
        "numParcelas": 3, "faturaId": 7, "dataCompra": "2026-11-20"
    }))
    .unwrap();
    assert_eq!(ok.descricao, "Mercado");
    assert_eq!(ok.data_compra.as_deref(), Some("2026-11-20"));

    // dataCompra vazia ou ausente → None.
    let sem_data = validar_dados_compra(&json!({
        "descricao": "X", "categoriaId": 1, "valorTotalCentavos": 1, "numParcelas": 1,
        "faturaId": 1, "dataCompra": ""
    }))
    .unwrap();
    assert_eq!(sem_data.data_compra, None);

    assert_eq!(
        validar_dados_compra(&json!({ "descricao": "" })).unwrap_err(),
        "Descrição é obrigatória"
    );
    assert_eq!(
        validar_dados_compra(&json!({ "descricao": "X", "categoriaId": 1, "valorTotalCentavos": 1, "numParcelas": 25, "faturaId": 1 })).unwrap_err(),
        "Número de parcelas deve ser de 1 a 24"
    );
    assert_eq!(
        validar_dados_compra(&json!({ "descricao": "X", "categoriaId": 1, "valorTotalCentavos": 1, "numParcelas": 1, "faturaId": 1, "dataCompra": "20/11/2026" })).unwrap_err(),
        "Data da compra deve ser YYYY-MM-DD"
    );
}

#[test]
fn datas_fatura_valida_e_erros() {
    let ok = validar_datas_fatura(&json!({
        "dataFechamento": "2026-11-03", "dataVencimento": "2026-11-10"
    }))
    .unwrap();
    assert_eq!(ok.data_fechamento, "2026-11-03");

    assert_eq!(
        validar_datas_fatura(&json!({ "dataFechamento": "x", "dataVencimento": "2026-11-10" }))
            .unwrap_err(),
        "Data de fechamento deve ser YYYY-MM-DD"
    );
    assert_eq!(
        validar_datas_fatura(&json!({ "dataFechamento": "2026-11-10", "dataVencimento": "2026-11-03" })).unwrap_err(),
        "O vencimento não pode ser anterior ao fechamento"
    );
}

#[test]
fn conta_fixa_valida_e_erros() {
    let ok = validar_dados_conta_fixa(&json!({
        "descricao": "Luz", "valorPadraoCentavos": 12000, "diaVencimento": 10
    }))
    .unwrap();
    assert_eq!(ok.descricao, "Luz");
    assert_eq!(ok.categoria_id, None);

    let com_cat = validar_dados_conta_fixa(&json!({
        "descricao": "Luz", "valorPadraoCentavos": 12000, "diaVencimento": 10, "categoriaId": 4
    }))
    .unwrap();
    assert_eq!(com_cat.categoria_id, Some(4));

    assert_eq!(
        validar_dados_conta_fixa(&json!({ "descricao": "Luz", "valorPadraoCentavos": 0, "diaVencimento": 10 })).unwrap_err(),
        "Valor deve ser um inteiro em centavos > 0"
    );
    assert_eq!(
        validar_dados_conta_fixa(&json!({ "descricao": "Luz", "valorPadraoCentavos": 1, "diaVencimento": 10, "categoriaId": 0 })).unwrap_err(),
        "Categoria inválida"
    );
}

#[test]
fn divisao_valida_e_erros() {
    let por_id = validar_dados_divisao(&json!({ "pessoaId": 3, "valorCentavos": 500 })).unwrap();
    assert_eq!(por_id.pessoa_id, Some(3));
    assert_eq!(por_id.nome, None);

    let por_nome = validar_dados_divisao(&json!({ "nome": " Ana ", "valorCentavos": 500 })).unwrap();
    assert_eq!(por_nome.nome.as_deref(), Some("Ana"));

    assert_eq!(
        validar_dados_divisao(&json!({ "valorCentavos": 500 })).unwrap_err(),
        "Informe a pessoa (pessoaId ou nome)"
    );
    assert_eq!(
        validar_dados_divisao(&json!({ "pessoaId": 3, "valorCentavos": 0 })).unwrap_err(),
        "Valor deve ser um inteiro em centavos > 0"
    );
}

#[test]
fn cabe_na_parcela_limite() {
    assert!(cabe_na_parcela(5000, 5000));
    assert!(!cabe_na_parcela(5001, 5000));
}
