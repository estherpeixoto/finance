// Utilitários de dinheiro para a UI. O domínio guarda tudo em centavos inteiros;
// estas funções só convertem para/da exibição em pt-BR. O servidor nunca formata.

/** Centavos inteiros → string em Real: `123456` → `"R$ 1.234,56"`. */
export function formatarBRL(centavos: number): string {
  const fmt = new Intl.NumberFormat('pt-BR', {
    style: 'currency',
    currency: 'BRL',
  })
  // Normaliza o espaço (o ICU usa espaço não separável entre "R$" e o número).
  return fmt.format(centavos / 100).replace(/\s/g, ' ')
}

/**
 * Texto digitado pelo usuário → centavos inteiros.
 * Convenção pt-BR: ponto é separador de milhar, vírgula é decimal.
 * `"R$ 1.234,56"` → `123456`; `"1234,5"` → `123450`; `"10"` → `1000`.
 * Entrada vazia ou inválida → `0`.
 *
 * Feito com matemática inteira sobre a string (sem multiplicar float), para
 * respeitar a regra de domínio "dinheiro é inteiro em centavos, nunca float".
 */
export function parseBRL(texto: string): number {
  if (!texto) return 0

  const limpo = texto.replace(/[^\d,.-]/g, '')
  if (!limpo || limpo === '-') return 0

  const negativo = limpo.startsWith('-')
  // pt-BR: remove milhares (ponto), vírgula vira o separador decimal.
  const normalizado = limpo.replace(/-/g, '').replace(/\./g, '').replace(',', '.')

  const [inteiroStr = '', fracStr = ''] = normalizado.split('.')
  if (!/^\d*$/.test(inteiroStr) || !/^\d*$/.test(fracStr)) return 0

  const reais = inteiroStr === '' ? 0 : Number(inteiroStr)
  const frac2 = (fracStr + '00').slice(0, 2)
  let centavos = reais * 100 + Number(frac2)

  // Terceira casa decimal arredonda o centavo (meio-para-cima).
  if (Number(fracStr.charAt(2)) >= 5) centavos += 1

  return negativo ? -centavos : centavos
}
