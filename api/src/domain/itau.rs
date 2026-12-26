//! Parser da planilha (.xlsx) do Itaú (espelha `server/utils/importadores/itau.ts`).
//!
//! No TS o xlsx era descompactado à mão (`fflate`) e os XMLs lidos com regex. Aqui
//! usamos `calamine`, que lê o .xlsx inteiro (zip + XML + shared strings). O layout
//! observado permanece: col B = data (serial do Excel), C = descrição, D = "Parcela X
//! de Y" (ou vazio), E = valor (negativo = pagamento/estorno). O vencimento da fatura
//! vem na célula numérica logo abaixo do rótulo "Vencimento".

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};

use super::importador::{LinhaImportada, ResultadoParse};

/// "463.15" → 46315; "-494.36" → -49436. Inteiro no caminho comum; float cru do
/// Excel cai no arredondamento. None para lixo.
pub fn parse_valor_decimal(texto: &str) -> Option<i64> {
    let limpo = texto.trim();
    if limpo.is_empty() {
        return None;
    }
    if let Some(v) = parse_decimal_exato(limpo) {
        return Some(v);
    }
    let n: f64 = limpo.parse().ok()?;
    if !n.is_finite() {
        return None;
    }
    Some((n * 100.0).round() as i64)
}

/// `^(-?)(\d+)(?:\.(\d{1,2}))?$` em matemática inteira. None se não casar.
fn parse_decimal_exato(s: &str) -> Option<i64> {
    let (neg, corpo) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (inteiro, frac) = match corpo.split_once('.') {
        Some((i, f)) => {
            if f.is_empty() || f.len() > 2 || !f.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (i, f)
        }
        None => (corpo, ""),
    };
    if inteiro.is_empty() || !inteiro.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let centavos = inteiro.parse::<i64>().ok()? * 100 + format!("{frac}00")[..2].parse::<i64>().ok()?;
    Some(if neg { -centavos } else { centavos })
}

/// Serial de data do Excel (base 1899-12-30) → "YYYY-MM-DD" (UTC, sem hora).
pub fn serial_para_data(serial: f64) -> Option<String> {
    if !serial.is_finite() || serial <= 0.0 {
        return None;
    }
    // Epoch do Excel = 1899-12-30; 25569 dias até 1970-01-01.
    let dias = serial.round() as i64 - 25569;
    Some(data_civil(dias))
}

/// Dias desde 1970-01-01 → "YYYY-MM-DD" (algoritmo de Howard Hinnant).
fn data_civil(z: i64) -> String {
    let z = z + 719468;
    let era = (if z >= 0 { z } else { z - 146096 }) / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Serial de uma célula numérica (data ou valor cru); None se não for numérica.
fn serial_de(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(f) => Some(*f),
        Data::Int(i) => Some(*i as f64),
        Data::DateTime(dt) => Some(dt.as_f64()),
        _ => None,
    }
}

/// Valor em centavos de uma célula numérica; None se não for numérica.
/// Passa pelo mesmo `parse_valor_decimal` do TS (inteiro no caminho comum).
fn valor_de(cell: &Data) -> Option<i64> {
    parse_valor_decimal(&serial_de(cell)?.to_string())
}

/// Texto de uma célula (só strings contam como texto, como o `t="s"` do TS).
fn texto_de(cell: Option<&Data>) -> String {
    match cell {
        Some(Data::String(s)) => s.clone(),
        Some(Data::DateTimeIso(s)) => s.clone(),
        _ => String::new(),
    }
}

/// Extrai "Parcela k de n" (não ancorado, case-insensitive) da coluna D.
fn extrair_parcela_itau(texto: &str) -> Option<(i64, i64)> {
    let low = texto.to_ascii_lowercase();
    let pos = low.find("parcela")?;
    let seg = low[pos + "parcela".len()..].trim_start();
    let k: String = seg.chars().take_while(|c| c.is_ascii_digit()).collect();
    if k.is_empty() {
        return None;
    }
    let apos_k = seg[k.len()..].trim_start();
    let apos_de = apos_k.strip_prefix("de")?;
    let apos_de_ws = apos_de.trim_start();
    if apos_de_ws.len() == apos_de.len() {
        return None; // exige espaço após "de"
    }
    let n: String = apos_de_ws.chars().take_while(|c| c.is_ascii_digit()).collect();
    if n.is_empty() {
        return None;
    }
    Some((k.parse().ok()?, n.parse().ok()?))
}

/// Lê a planilha do Itaú a partir dos bytes do xlsx.
pub fn ler_planilha_itau(bytes: &[u8]) -> Result<ResultadoParse, String> {
    let cursor = Cursor::new(bytes.to_vec());
    let mut wb: Xlsx<_> =
        open_workbook_from_rs(cursor).map_err(|_| "Arquivo xlsx inválido".to_string())?;
    let nome = wb
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "Planilha do Itaú não reconhecida".to_string())?;
    let range = wb
        .worksheet_range(&nome)
        .map_err(|_| "Planilha do Itaú não reconhecida".to_string())?;

    let (start_row, start_col) = range.start().unwrap_or((0, 0));
    let altura = range.height() as u32;
    let largura = range.width() as u32;

    // Vencimento: célula numérica logo abaixo do rótulo "Vencimento".
    let mut vencimento_detectado: Option<String> = None;
    let mut rotulo: Option<(u32, u32)> = None;
    'busca: for rr in 0..altura {
        for cc in 0..largura {
            if let Some(Data::String(s)) = range.get((rr as usize, cc as usize)) {
                if s.trim() == "Vencimento" {
                    rotulo = Some((start_row + rr, start_col + cc));
                    break 'busca;
                }
            }
        }
    }
    if let Some((lr, lc)) = rotulo {
        for rr in 0..altura {
            let abs = start_row + rr;
            if abs <= lr {
                continue;
            }
            if let Some(cell) = range.get(((abs - start_row) as usize, (lc - start_col) as usize)) {
                if let Some(serial) = serial_de(cell) {
                    vencimento_detectado = serial_para_data(serial);
                    break;
                }
            }
        }
    }

    let mut linhas = Vec::new();
    let mut ignoradas = 0;

    for rr in 0..altura {
        let abs = start_row + rr;
        let b = range.get_value((abs, 1)); // B = data (serial)
        let c = range.get_value((abs, 2)); // C = descrição
        let d = range.get_value((abs, 3)); // D = parcelamento
        let e = range.get_value((abs, 4)); // E = valor

        let descricao = texto_de(c).trim().to_string();
        let serial = b.and_then(serial_de);
        let valor = e.and_then(valor_de);

        // Transação: B numérico (data), C texto não-vazio, E numérico (valor).
        if serial.is_none() || valor.is_none() || descricao.is_empty() {
            continue;
        }

        let Some(data_compra) = serial_para_data(serial.unwrap()) else {
            ignoradas += 1;
            continue;
        };
        let (parcela_atual, parcela_total) = extrair_parcela_itau(&texto_de(d)).unwrap_or((1, 1));

        linhas.push(LinhaImportada {
            titulo_original: descricao.clone(), // imutável = o vínculo de dedup
            titulo_base: descricao,             // no Itaú a parcela vem em coluna à parte
            data_compra,
            valor_centavos: valor.unwrap(),
            parcela_atual,
            parcela_total,
        });
    }

    Ok(ResultadoParse { linhas, ignoradas, vencimento_detectado })
}

/// Entrada do registro: recebe o conteúdo do arquivo em base64.
pub fn parse_itau(conteudo_base64: &str) -> Result<ResultadoParse, String> {
    let bytes = base64_decode(conteudo_base64).ok_or_else(|| "Base64 inválido".to_string())?;
    ler_planilha_itau(&bytes)
}

/// Decodifica base64 padrão (ignora espaços/quebras; para no primeiro '=').
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for ch in s.bytes() {
        let v: u32 = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'a'..=b'z' => (ch - b'a' + 26) as u32,
            b'0'..=b'9' => (ch - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}
