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
