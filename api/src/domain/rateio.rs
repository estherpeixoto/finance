//! Rateio de um valor em centavos (espelha `server/utils/rateio.ts`).
//!
//! Dinheiro é inteiro em centavos. `reescalar_partes` replica a aritmética em ponto
//! flutuante do original (f64 = `number` do JS; todos os valores são não-negativos,
//! então `floor`/`round` coincidem) para ter paridade exata com o app atual.

/// Divide `total_centavos` em `n` partes; o resto da divisão inteira vai na 1ª.
pub fn ratear(total_centavos: i64, n: i64) -> Vec<i64> {
    assert!(total_centavos >= 0, "totalCentavos deve ser inteiro >= 0");
    assert!(n >= 1, "n deve ser inteiro >= 1");
    let base = total_centavos / n;
    let resto = total_centavos - base * n;
    (0..n).map(|i| if i == 0 { base + resto } else { base }).collect()
}

/// Reescala `partes` (somando ≤ `valor_ref`) para `novo_valor`, mantendo as proporções.
/// Fecha os centavos pelo método do maior resto; o total nunca ultrapassa `novo_valor`
/// (a "sua parte" absorve a sobra). Com `valor_ref <= 0`, todas as partes viram 0.
pub fn reescalar_partes(partes: &[i64], valor_ref: i64, novo_valor: i64) -> Vec<i64> {
    assert!(novo_valor >= 0, "novoValor deve ser inteiro >= 0");
    if valor_ref <= 0 {
        return vec![0; partes.len()];
    }

    let exatos: Vec<f64> =
        partes.iter().map(|&p| (novo_valor as f64 * p as f64) / valor_ref as f64).collect();
    let piso: Vec<i64> = exatos.iter().map(|e| e.floor() as i64).collect();
    let soma_piso: i64 = piso.iter().sum();
    let soma_partes: i64 = partes.iter().sum();
    let alvo = ((novo_valor as f64 * soma_partes as f64) / valor_ref as f64).round() as i64;

    let mut resultado = piso;
    // Distribui a diferença (centavos) às partes de maior resto fracionário (empate: menor índice).
    let mut ordem: Vec<(usize, f64)> =
        exatos.iter().enumerate().map(|(i, e)| (i, e - e.floor())).collect();
    ordem.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let mut resto = alvo - soma_piso;
    for &(i, _) in &ordem {
        if resto <= 0 {
            break;
        }
        resultado[i] += 1;
        resto -= 1;
    }
    resultado
}
