//! Validações puras sobre o corpo JSON (espelham `server/utils/validacao*.ts`).
//!
//! Cada função devolve `Result<Dados, String>`; o handler faz `abort_with(400, erro)`,
//! preservando o status 400 e as mensagens em português do app atual.

use serde_json::{Map, Value};

type Obj = Map<String, Value>;

/// Inteiro JSON (número sem parte fracionária), ou `None`.
fn inteiro(valor: Option<&Value>) -> Option<i64> {
    valor.and_then(|v| v.as_i64())
}

fn inteiro_positivo(valor: Option<&Value>) -> Option<i64> {
    inteiro(valor).filter(|&n| n > 0)
}

/// Campo string "trimado" (ou vazio quando ausente/não-string), como `typeof === 'string' ? trim() : ''`.
fn texto(obj: &Obj, chave: &str) -> String {
    obj.get(chave).and_then(|v| v.as_str()).unwrap_or("").trim().to_string()
}

fn eh_hex(cor: &str) -> bool {
    cor.len() == 7 && cor.starts_with('#') && cor[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// `YYYY-MM-DD` (só o formato, como o regex do app).
fn eh_data(s: &str) -> bool {
    let b = s.as_bytes();
    s.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

// --- Cartão ---------------------------------------------------------------

#[derive(Debug)]
pub struct DadosCartao {
    pub nome: String,
    pub cor: String,
    pub limite_centavos: i64,
    pub dia_fechamento: i64,
    pub dia_vencimento: i64,
}

pub fn validar_dados_cartao(corpo: &Value) -> Result<DadosCartao, String> {
    let obj = corpo.as_object().ok_or("Corpo inválido")?;

    let nome = texto(obj, "nome");
    if nome.is_empty() {
        return Err("Nome é obrigatório".into());
    }

    let cor = match obj.get("cor").and_then(|v| v.as_str()) {
        Some(c) if eh_hex(c) => c.to_string(),
        _ => return Err("Cor deve ser um hex #RRGGBB".into()),
    };

    let limite_centavos = match inteiro(obj.get("limiteCentavos")) {
        Some(n) if n >= 0 => n,
        _ => return Err("Limite deve ser um inteiro em centavos ≥ 0".into()),
    };

    let dia_fechamento = match inteiro(obj.get("diaFechamento")) {
        Some(n) if (1..=31).contains(&n) => n,
        _ => return Err("Dia de fechamento deve ser inteiro de 1 a 31".into()),
    };

    let dia_vencimento = match inteiro(obj.get("diaVencimento")) {
        Some(n) if (1..=31).contains(&n) => n,
        _ => return Err("Dia de vencimento deve ser inteiro de 1 a 31".into()),
    };

    Ok(DadosCartao { nome, cor, limite_centavos, dia_fechamento, dia_vencimento })
}

// --- Compra ---------------------------------------------------------------

#[derive(Debug)]
pub struct DadosCompra {
    pub descricao: String,
    pub categoria_id: i64,
    pub valor_total_centavos: i64,
    pub num_parcelas: i64,
    pub fatura_id: i64,
    pub data_compra: Option<String>,
}

pub fn validar_dados_compra(corpo: &Value) -> Result<DadosCompra, String> {
    let obj = corpo.as_object().ok_or("Corpo inválido")?;

    let descricao = texto(obj, "descricao");
    if descricao.is_empty() {
        return Err("Descrição é obrigatória".into());
    }

    let categoria_id = inteiro_positivo(obj.get("categoriaId")).ok_or("Categoria é obrigatória")?;

    let valor_total_centavos = inteiro_positivo(obj.get("valorTotalCentavos"))
        .ok_or("Valor deve ser um inteiro em centavos > 0")?;

    let num_parcelas = match inteiro(obj.get("numParcelas")) {
        Some(n) if (1..=24).contains(&n) => n,
        _ => return Err("Número de parcelas deve ser de 1 a 24".into()),
    };

    let fatura_id = inteiro_positivo(obj.get("faturaId")).ok_or("Fatura é obrigatória")?;

    let data_compra = match obj.get("dataCompra") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.is_empty() => None,
        Some(Value::String(s)) if eh_data(s) => Some(s.clone()),
        Some(_) => return Err("Data da compra deve ser YYYY-MM-DD".into()),
    };

    Ok(DadosCompra {
        descricao,
        categoria_id,
        valor_total_centavos,
        num_parcelas,
        fatura_id,
        data_compra,
    })
}

// --- Fatura (edição de datas) --------------------------------------------

#[derive(Debug)]
pub struct DatasFatura {
    pub data_fechamento: String,
    pub data_vencimento: String,
}

pub fn validar_datas_fatura(corpo: &Value) -> Result<DatasFatura, String> {
    let obj = corpo.as_object().ok_or("Corpo inválido")?;

    let data_fechamento = match obj.get("dataFechamento").and_then(|v| v.as_str()) {
        Some(s) if eh_data(s) => s.to_string(),
        _ => return Err("Data de fechamento deve ser YYYY-MM-DD".into()),
    };
    let data_vencimento = match obj.get("dataVencimento").and_then(|v| v.as_str()) {
        Some(s) if eh_data(s) => s.to_string(),
        _ => return Err("Data de vencimento deve ser YYYY-MM-DD".into()),
    };
    // Comparação lexicográfica de YYYY-MM-DD = cronológica.
    if data_vencimento < data_fechamento {
        return Err("O vencimento não pode ser anterior ao fechamento".into());
    }

    Ok(DatasFatura { data_fechamento, data_vencimento })
}

// --- Conta fixa -----------------------------------------------------------

#[derive(Debug)]
pub struct DadosContaFixa {
    pub descricao: String,
    pub valor_padrao_centavos: i64,
    pub dia_vencimento: i64,
    pub categoria_id: Option<i64>,
}

pub fn validar_dados_conta_fixa(corpo: &Value) -> Result<DadosContaFixa, String> {
    let obj = corpo.as_object().ok_or("Corpo inválido")?;

    let descricao = texto(obj, "descricao");
    if descricao.is_empty() {
        return Err("Descrição é obrigatória".into());
    }

    let valor_padrao_centavos = match inteiro(obj.get("valorPadraoCentavos")) {
        Some(n) if n > 0 => n,
        _ => return Err("Valor deve ser um inteiro em centavos > 0".into()),
    };

    let dia_vencimento = match inteiro(obj.get("diaVencimento")) {
        Some(n) if (1..=31).contains(&n) => n,
        _ => return Err("Dia de vencimento deve ser de 1 a 31".into()),
    };

    let categoria_id = match obj.get("categoriaId") {
        None | Some(Value::Null) => None,
        Some(v) => match v.as_i64() {
            Some(n) if n > 0 => Some(n),
            _ => return Err("Categoria inválida".into()),
        },
    };

    Ok(DadosContaFixa { descricao, valor_padrao_centavos, dia_vencimento, categoria_id })
}

// --- Divisão --------------------------------------------------------------

#[derive(Debug)]
pub struct DadosDivisao {
    pub pessoa_id: Option<i64>,
    pub nome: Option<String>,
    pub valor_centavos: i64,
}

/// Valida o corpo de criação de uma divisão: (pessoaId ou nome) + valor.
pub fn validar_dados_divisao(corpo: &Value) -> Result<DadosDivisao, String> {
    let obj = corpo.as_object().ok_or("Corpo inválido")?;

    let pessoa_id = inteiro_positivo(obj.get("pessoaId"));
    let nome = texto(obj, "nome");
    if pessoa_id.is_none() && nome.is_empty() {
        return Err("Informe a pessoa (pessoaId ou nome)".into());
    }

    let valor_centavos =
        inteiro_positivo(obj.get("valorCentavos")).ok_or("Valor deve ser um inteiro em centavos > 0")?;

    Ok(DadosDivisao {
        pessoa_id,
        nome: if nome.is_empty() { None } else { Some(nome) },
        valor_centavos,
    })
}

/// A soma das divisões não pode passar do valor da parcela.
pub fn cabe_na_parcela(novo_total: i64, valor_parcela: i64) -> bool {
    novo_total <= valor_parcela
}
