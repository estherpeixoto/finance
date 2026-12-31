//! Funções puras de data do domínio (espelha `server/utils/datas.ts`).
//!
//! Datas são "sem hora" (`YYYY-MM-DD`) e avaliadas no fuso America/Sao_Paulo.
//! Trabalhamos com strings `YYYY-MM-DD` e inteiros — a comparação lexicográfica
//! de `YYYY-MM-DD` já é cronológica — e a aritmética de mês/ano é feita à mão,
//! para não depender de conversões de fuso nem do calendário do Jiff.

use laravel::time::Dates;

/// Último dia do mês (1–12), tratando ano bissexto.
pub fn ultimo_dia_do_mes(ano: i64, mes: i64) -> i64 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => panic!("mês inválido: {mes}"),
    }
}

fn montar_data(ano: i64, mes: i64, dia: i64) -> String {
    format!("{ano:04}-{mes:02}-{dia:02}")
}

/// Próxima data `YYYY-MM-DD` cujo dia do mês é `dia`.
/// Se o mês não tem esse dia (ex.: 31 em fevereiro), usa o último dia do mês.
/// `inclusive` (padrão true): aceita a própria `a_partir_de`; senão, exige data estritamente maior.
pub fn proxima_ocorrencia_do_dia(dia: i64, a_partir_de: &str, inclusive: bool) -> String {
    let ano: i64 = a_partir_de[0..4].parse().expect("ano YYYY");
    let mes: i64 = a_partir_de[5..7].parse().expect("mês MM");

    // Candidata no mês de `a_partir_de`.
    let candidata = montar_data(ano, mes, dia.min(ultimo_dia_do_mes(ano, mes)));
    let serve = if inclusive {
        candidata.as_str() >= a_partir_de
    } else {
        candidata.as_str() > a_partir_de
    };
    if serve {
        return candidata;
    }

    // Senão, mês seguinte (com virada de ano).
    let (prox_ano, prox_mes) = if mes == 12 { (ano + 1, 1) } else { (ano, mes + 1) };
    montar_data(prox_ano, prox_mes, dia.min(ultimo_dia_do_mes(prox_ano, prox_mes)))
}

/// Mês seguinte de um `YYYY-MM` (vira o ano em dezembro). `"2026-12"` → `"2027-01"`.
pub fn mes_seguinte(mes_ref: &str) -> String {
    let ano: i64 = mes_ref[0..4].parse().expect("ano YYYY");
    let mes: i64 = mes_ref[5..7].parse().expect("mês MM");
    if mes == 12 {
        format!("{:04}-01", ano + 1)
    } else {
        format!("{:04}-{:02}", ano, mes + 1)
    }
}

/// Data de hoje (`YYYY-MM-DD`) no fuso America/Sao_Paulo (nunca o relógio do banco).
pub fn hoje_em_sao_paulo() -> laravel::Result<String> {
    Ok(laravel::now().in_tz("America/Sao_Paulo")?.format("%Y-%m-%d").to_string())
}
