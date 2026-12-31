//! Importação de contas fixas por CSV `descricao;valor;data_vencimento`
//! (espelha `server/utils/importarContasFixas.ts`).
//!
//! Vínculo/dedup por `descricao` (única): reimportar atualiza o valor-padrão e o dia do
//! template, em vez de duplicar. Parser puro, sem regex (sem dep nova).

use laravel::db;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinhaContaCsv {
    pub descricao: String,
    pub valor_padrao_centavos: i64,
    pub dia_vencimento: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoImportContas {
    pub novas: i64,
    pub atualizadas: i64,
    pub total: i64,
}

fn so_digitos(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// "1800,00" → 180000; "1.800,00" → 180000. Matemática inteira. `None` se inválido.
/// Fiel ao TS: o sinal é descartado (nunca devolve negativo).
fn parse_valor(texto: &str) -> Option<i64> {
    let limpo: String = texto
        .trim()
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-')
        .collect();
    let s = limpo.strip_prefix('-').unwrap_or(&limpo);
    if s.contains('-') || s.matches(',').count() > 1 {
        return None;
    }

    let mut partes = s.splitn(2, ',');
    let parte_inteira = partes.next().unwrap_or("");
    let parte_frac = partes.next();

    if let Some(f) = parte_frac {
        if f.is_empty() || f.len() > 2 || !so_digitos(f) {
            return None;
        }
    }

    if parte_inteira.is_empty() {
        return None;
    }
    if parte_inteira.contains('.') {
        let grupos: Vec<&str> = parte_inteira.split('.').collect();
        if grupos[0].len() > 3 || !so_digitos(grupos[0]) {
            return None;
        }
        if grupos[1..].iter().any(|g| g.len() != 3 || !so_digitos(g)) {
            return None;
        }
    } else if !so_digitos(parte_inteira) {
        return None;
    }

    let inteiro: i64 = parte_inteira.replace('.', "").parse().ok()?;
    let frac_str = format!("{}00", parte_frac.unwrap_or(""));
    let frac: i64 = frac_str[..2].parse().ok()?;
    Some(inteiro * 100 + frac)
}

/// Dia do vencimento: aceita "25", "2026-12-25" ou "25/12". `None` se fora de 1–31.
fn parse_dia(texto: &str) -> Option<i64> {
    let t = texto.trim();
    let dia: Option<i64> = if (1..=2).contains(&t.len()) && so_digitos(t) {
        t.parse().ok()
    } else if t.len() == 10 && t.as_bytes()[4] == b'-' && t.as_bytes()[7] == b'-' {
        t[8..10].parse().ok()
    } else if let Some((cabeca, _)) = t.split_once('/') {
        if (1..=2).contains(&cabeca.len()) && so_digitos(cabeca) { cabeca.parse().ok() } else { None }
    } else {
        None
    };
    dia.filter(|d| (1..=31).contains(d))
}

/// Lê o CSV `descricao;valor;data_vencimento`. Ignora branco e o cabeçalho (1ª coluna
/// começando com "descri"). Remove BOM. Erro numa linha malformada.
pub fn parse_contas_csv(texto: &str) -> Result<Vec<LinhaContaCsv>, String> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = Vec::new();
    for bruta in texto.split('\n') {
        let linha = bruta.trim_end_matches('\r').trim();
        if linha.is_empty() {
            continue;
        }

        let campos: Vec<&str> = linha.split(';').collect();
        let descricao = campos.first().map(|c| c.trim()).unwrap_or("");
        if descricao.to_lowercase().starts_with("descri") {
            continue; // cabeçalho
        }

        if campos.len() < 3 {
            return Err(format!(
                "Linha inválida (esperado \"descricao;valor;data_vencimento\"): \"{linha}\""
            ));
        }
        let valor = parse_valor(campos[1]);
        let dia = parse_dia(campos[2]);
        match (descricao.is_empty(), valor, dia) {
            (false, Some(v), Some(d)) if v > 0 => linhas.push(LinhaContaCsv {
                descricao: descricao.to_string(),
                valor_padrao_centavos: v,
                dia_vencimento: d,
            }),
            _ => return Err(format!("Linha inválida: \"{linha}\"")),
        }
    }
    Ok(linhas)
}

/// Importa as linhas: find-or-create por `descricao`. Existente → atualiza valor/dia;
/// nova → insere. Idempotente. Em transação.
pub async fn importar_contas_fixas(
    usuario_id: i64,
    linhas: &[LinhaContaCsv],
) -> laravel::Result<ResultadoImportContas> {
    db::transaction(async |_tx| {
        let mut novas = 0;
        let mut atualizadas = 0;
        for l in linhas {
            let existente = db::query!(
                "SELECT id FROM conta_fixa WHERE descricao = {l.descricao} AND user_id = {usuario_id}"
            )
            .scalar::<i64>()
            .await?;
            if let Some(id) = existente {
                db::query!(
                    "UPDATE conta_fixa SET valor_padrao_centavos = {l.valor_padrao_centavos}, \
                            dia_vencimento = {l.dia_vencimento} WHERE id = {id}"
                )
                .update()
                .await?;
                atualizadas += 1;
            } else {
                db::query!(
                    "INSERT INTO conta_fixa (user_id, descricao, valor_padrao_centavos, dia_vencimento) \
                     VALUES ({usuario_id}, {l.descricao}, {l.valor_padrao_centavos}, {l.dia_vencimento})"
                )
                .insert()
                .await?;
                novas += 1;
            }
        }
        Ok(ResultadoImportContas { novas, atualizadas, total: linhas.len() as i64 })
    })
    .await
}
