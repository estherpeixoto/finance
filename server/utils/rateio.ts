// Rateio de um valor em centavos em N partes iguais.
//
// Mesma regra das parcelas (compra.ts): divisão inteira e o resto vai na 1ª parte,
// para que a soma das partes seja exatamente o total (dinheiro é inteiro em centavos).

/** Divide `totalCentavos` em `n` partes; o resto da divisão inteira vai na 1ª. */
export function ratear(totalCentavos: number, n: number): number[] {
  if (!Number.isInteger(totalCentavos) || totalCentavos < 0) {
    throw new Error('totalCentavos deve ser inteiro >= 0')
  }
  if (!Number.isInteger(n) || n < 1) {
    throw new Error('n deve ser inteiro >= 1')
  }
  const base = Math.floor(totalCentavos / n)
  const resto = totalCentavos - base * n
  return Array.from({ length: n }, (_, i) => (i === 0 ? base + resto : base))
}

/**
 * Reescala `partes` (centavos, somando ≤ `valorRef`) para um `novoValor`, mantendo as
 * proporções de cada parte. Usado quando o valor de uma conta muda de um mês para o
 * outro: as partes das pessoas acompanham na mesma proporção.
 *
 * Fecha os centavos com o método do maior resto, então o total das partes é exatamente
 * `round(novoValor * soma/valorRef)` e nunca ultrapassa `novoValor` (a "sua parte"
 * absorve a sobra). Com `valorRef <= 0`, todas as partes viram 0.
 */
export function reescalarPartes(partes: number[], valorRef: number, novoValor: number): number[] {
  if (!Number.isInteger(novoValor) || novoValor < 0) {
    throw new Error('novoValor deve ser inteiro >= 0')
  }
  if (valorRef <= 0) return partes.map(() => 0)

  const exatos = partes.map(p => (novoValor * p) / valorRef)
  const piso = exatos.map(Math.floor)
  const somaPiso = piso.reduce((a, b) => a + b, 0)
  const somaPartes = partes.reduce((a, b) => a + b, 0)
  const alvo = Math.round((novoValor * somaPartes) / valorRef)

  const resultado = piso.slice()
  // Distribui a diferença (centavos) às partes de maior resto fracionário.
  const ordem = exatos
    .map((e, i) => ({ i, frac: e - Math.floor(e) }))
    .sort((a, b) => b.frac - a.frac || a.i - b.i)
  let resto = alvo - somaPiso
  for (let k = 0; k < ordem.length && resto > 0; k++) {
    resultado[ordem[k]!.i]!++
    resto--
  }
  return resultado
}
