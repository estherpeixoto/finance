//! Parsers de fatura, um por banco (espelha `server/utils/importadores/`).
//!
//! Puros e testáveis: recebem o conteúdo do arquivo e devolvem linhas normalizadas.
//! O título original é imutável e é o vínculo de deduplicação (ver `importacao.rs`).
//! Itaú (xlsx) ainda não foi portado — depende de uma dependência de descompactação.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinhaImportada {
    /// Texto imutável do extrato (o vínculo de deduplicação).
    pub titulo_original: String,
    /// Título sem o sufixo de parcela (nome fantasia inicial).
    pub titulo_base: String,
    pub data_compra: String,
    pub valor_centavos: i64,
    pub parcela_atual: i64,
    pub parcela_total: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ResultadoParse {
    pub linhas: Vec<LinhaImportada>,
    pub ignoradas: i64,
    /// Alguns bancos trazem o vencimento no próprio arquivo (ex.: Itaú); None quando não.
    pub vencimento_detectado: Option<String>,
}

type ParseFn = fn(&str) -> Result<ResultadoParse, String>;

pub struct Importador {
    pub id: &'static str,
    pub nome: &'static str,
    /// true = arquivo binário (xlsx); o cliente envia o conteúdo em base64.
    pub binario: bool,
    pub parse: ParseFn,
}

/// Bancos suportados na importação de fatura (ordem = ordem no `<select>`).
pub fn importadores() -> Vec<Importador> {
    vec![
        Importador { id: "nubank", nome: "Nubank", binario: false, parse: |c| Ok(parse_nubank(c)) },
        Importador { id: "inter", nome: "Banco Inter", binario: false, parse: |c| Ok(parse_inter(c)) },
        Importador {
            id: "itau",
            nome: "Itaú",
            binario: true,
            parse: |c| super::itau::parse_itau(c),
        },
    ]
}

pub fn obter_importador(origem: &str) -> Option<Importador> {
    importadores().into_iter().find(|i| i.id == origem)
}

// --- Conversões de valor/data (sem regex, matemática inteira) ---

fn so_digitos(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// Valida o formato pt-BR aceito: `\d{1,3}(\.\d{3})*(,\d{1,2})?` ou `\d+(,\d{1,2})?`.
fn formato_valido(corpo: &str) -> bool {
    let inteiro = match corpo.split_once(',') {
        Some((i, f)) => {
            if f.is_empty() || f.len() > 2 || !so_digitos(f) {
                return false;
            }
            i
        }
        None => corpo,
    };
    // Alternativa B: inteiro são só dígitos (grupos de milhar tratados abaixo).
    if so_digitos(inteiro) {
        return true;
    }
    // Alternativa A: grupos de milhar (primeiro 1-3 dígitos, demais exatamente 3).
    let grupos: Vec<&str> = inteiro.split('.').collect();
    if grupos.len() < 2 {
        return false;
    }
    if grupos[0].is_empty() || grupos[0].len() > 3 || !so_digitos(grupos[0]) {
        return false;
    }
    grupos[1..].iter().all(|g| g.len() == 3 && so_digitos(g))
}

/// "293,53" → 29353; "1.234,56" → 123456; "-R$ 894,27" → -89427. None se inválido.
pub fn parse_valor_br(texto: &str) -> Option<i64> {
    let limpo: String = texto
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-')
        .collect();
    if limpo.is_empty() {
        return None;
    }
    let negativo = limpo.starts_with('-');
    let corpo = limpo.strip_prefix('-').unwrap_or(&limpo);
    if !formato_valido(corpo) {
        return None;
    }
    let sem_pontos: String = corpo.chars().filter(|c| *c != '.').collect();
    let (inteiro, frac) = match sem_pontos.split_once(',') {
        Some((i, f)) => (i.to_string(), f.to_string()),
        None => (sem_pontos, String::new()),
    };
    let frac2: i64 = format!("{frac}00")[..2].parse().ok()?;
    let centavos = inteiro.parse::<i64>().ok()? * 100 + frac2;
    Some(if negativo { -centavos } else { centavos })
}

/// Divide uma linha CSV em campos, respeitando aspas duplas (e "" como aspa literal).
pub fn campos_csv(linha: &str) -> Vec<String> {
    let mut campos = Vec::new();
    let mut atual = String::new();
    let mut dentro_aspas = false;
    let chars: Vec<char> = linha.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            if dentro_aspas && chars.get(i + 1) == Some(&'"') {
                atual.push('"');
                i += 1;
            } else {
                dentro_aspas = !dentro_aspas;
            }
        } else if c == ',' && !dentro_aspas {
            campos.push(std::mem::take(&mut atual));
        } else {
            atual.push(c);
        }
        i += 1;
    }
    campos.push(atual);
    campos
}

fn eh_data_iso(s: &str) -> bool {
    let b = s.as_bytes();
    s.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..].iter().all(u8::is_ascii_digit)
}

/// "11/11/2026" → "2026-11-11". Fatiamento puro (sem fuso). None se inválida.
fn data_br_para_iso(texto: &str) -> Option<String> {
    let partes: Vec<&str> = texto.trim().split('/').collect();
    if partes.len() != 3 {
        return None;
    }
    let (d, m, y) = (partes[0], partes[1], partes[2]);
    if d.len() != 2 || m.len() != 2 || y.len() != 4 || !so_digitos(d) || !so_digitos(m) || !so_digitos(y) {
        return None;
    }
    Some(format!("{y}-{m}-{d}"))
}

/// Extrai "Parcela k/n" de um texto solto (coluna "Tipo" do Inter), não ancorado.
fn extrair_parcela_tipo(texto: &str) -> Option<(i64, i64)> {
    let pos = texto.to_ascii_lowercase().find("parcela")?;
    let depois = &texto[pos + "parcela".len()..];
    let aparado = depois.trim_start();
    if aparado.len() == depois.len() {
        return None; // exige ao menos um espaço após "Parcela"
    }
    let k_dig: String = aparado.chars().take_while(|c| c.is_ascii_digit()).collect();
    if k_dig.is_empty() {
        return None;
    }
    let resto = aparado[k_dig.len()..].strip_prefix('/')?;
    let n_dig: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    if n_dig.is_empty() {
        return None;
    }
    Some((k_dig.parse().ok()?, n_dig.parse().ok()?))
}

/// Extrai `(base, k, n)` do sufixo "- Parcela k/n" ao fim do título (Nubank).
fn extrair_parcela_titulo(titulo: &str) -> Option<(String, i64, i64)> {
    let pos = titulo.to_ascii_lowercase().rfind("parcela")?;
    let depois = &titulo[pos + "parcela".len()..];
    let aparado = depois.trim_start();
    if aparado.len() == depois.len() {
        return None;
    }
    let (k_str, n_str) = aparado.trim_end().split_once('/')?;
    let k: i64 = k_str.parse().ok()?;
    let n: i64 = n_str.parse().ok()?; // ancorado no fim ⇒ n é só dígitos
    let antes = titulo[..pos].trim_end();
    if !antes.ends_with('-') {
        return None; // exige o separador "- "
    }
    let base = antes[..antes.len() - 1].trim_end().to_string();
    Some((base, k, n))
}

/// Parser do CSV de fatura do Nubank. Cabeçalho `date,title,amount`.
pub fn parse_nubank(texto: &str) -> ResultadoParse {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = Vec::new();
    let mut ignoradas = 0;

    for bruta in texto.split('\n') {
        let linha = bruta.trim();
        if linha.is_empty() {
            continue;
        }
        let campos = campos_csv(linha);
        if campos.len() < 3 {
            ignoradas += 1; // ex.: a linha do total somado à mão
            continue;
        }
        let data = campos[0].trim();
        let titulo = campos[1].trim();
        let valor = parse_valor_br(&campos[2]);

        if !eh_data_iso(data) || titulo.is_empty() || valor.is_none() {
            if data.to_lowercase() != "date" {
                ignoradas += 1;
            }
            continue;
        }

        let (titulo_base, parcela_atual, parcela_total) = match extrair_parcela_titulo(titulo) {
            Some((base, k, n)) => (base, k, n),
            None => (titulo.to_string(), 1, 1),
        };
        linhas.push(LinhaImportada {
            titulo_original: titulo.to_string(),
            titulo_base,
            data_compra: data.to_string(),
            valor_centavos: valor.unwrap(),
            parcela_atual,
            parcela_total,
        });
    }

    ResultadoParse { linhas, ignoradas, vencimento_detectado: None }
}

/// Parser do CSV de fatura do Banco Inter. Cabeçalho com BOM, aspas em tudo,
/// parcela na coluna "Tipo", data DD/MM/YYYY, valor "R$ x,yy".
pub fn parse_inter(texto: &str) -> ResultadoParse {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = Vec::new();
    let mut ignoradas = 0;

    for bruta in texto.split('\n') {
        let linha = bruta.trim();
        if linha.is_empty() {
            continue;
        }
        let campos = campos_csv(linha);
        if campos.len() < 5 {
            ignoradas += 1;
            continue;
        }
        let data_compra = data_br_para_iso(&campos[0]);
        // Colapsa espaços repetidos do extrato.
        let lancamento = campos[1].split_whitespace().collect::<Vec<_>>().join(" ");
        let tipo = campos[3].trim();
        let valor = parse_valor_br(&campos[4]);

        if data_compra.is_none() || lancamento.is_empty() || valor.is_none() {
            if campos[0].trim().to_lowercase() != "data" {
                ignoradas += 1;
            }
            continue;
        }
        let valor_centavos = valor.unwrap();

        // Pagamento da fatura anterior: não é lançamento desta fatura.
        if valor_centavos < 0 && lancamento.to_lowercase().contains("pagamento de fatura") {
            ignoradas += 1;
            continue;
        }

        let (parcela_atual, parcela_total, com_parcela) = match extrair_parcela_tipo(tipo) {
            Some((k, n)) => (k, n, true),
            None => (1, 1, false),
        };
        let titulo_original = if com_parcela {
            format!("{lancamento} - Parcela {parcela_atual}/{parcela_total}")
        } else {
            lancamento.clone()
        };
        linhas.push(LinhaImportada {
            titulo_original,
            titulo_base: lancamento,
            data_compra: data_compra.unwrap(),
            valor_centavos,
            parcela_atual,
            parcela_total,
        });
    }

    ResultadoParse { linhas, ignoradas, vencimento_detectado: None }
}
