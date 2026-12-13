import { describe, expect, it } from 'vitest'
import { parseNubank, parseValorBR } from '../server/utils/importadores/nubank'

// Trecho fiel ao CSV de exemplo (fatura Nubank com vencimento 14/01/2027),
// incluindo cabeçalho, linha em branco e a última linha (total somado à mão).
const CSV = `date,title,amount
2026-12-07,Economart - Parcela 2/2,"293,53"
2026-12-07,Limite convertido em saldo na sua conta do Nubank - 2/6,"420,99"
2026-12-07,Shopee *Shopfavs - Parcela 2/12,"64,57"
2026-12-07,Ec *Pichauinforma - Parcela 2/12,"81,25"
2026-12-07,Pet Love*Or10949953968 - Parcela 2/2,"93,36"
2026-12-07,Chilli Beans - Parcela 2/3,"146,66"
2026-12-07,Petsupermark*Clube Qg5 - Parcela 2/12,"10,99"
2026-12-07,Clínica de Estética da Thaís - Parcela 5/12,"225,00"
2026-12-07,Evo*Veterinaria S - Parcela 4/6,"183,83"
2026-12-07,Pagamento*Veterinaria - Parcela 4/6,"204,58"
2026-12-07,Amazon - Parcela 4/12,"108,25"
2026-12-07,Loja do Elton - Parcela 5/5,"800,00"
2026-12-07,Nova Itapemirim - Parcela 5/6,"63,76"
2026-12-07,Amazonmktplc*Drivenewc - Parcela 5/12,"108,25"
2026-12-07,Paradise Boutique - Parcela 6/7,"125,86"
2026-12-07,Ribeilar - Parcela 5/10,"103,60"

3034,48`

describe('parseValorBR', () => {
  it('converte valores pt-BR para centavos inteiros', () => {
    expect(parseValorBR('293,53')).toBe(29353)
    expect(parseValorBR('10,99')).toBe(1099)
    expect(parseValorBR('800,00')).toBe(80000)
    expect(parseValorBR('1.234,56')).toBe(123456)
    expect(parseValorBR('1.000')).toBe(100000)
  })

  it('rejeita texto inválido', () => {
    expect(parseValorBR('abc')).toBeNull()
    expect(parseValorBR('')).toBeNull()
  })
})

describe('parseNubank', () => {
  it('lê as 16 linhas e ignora cabeçalho, branco e o total manual', () => {
    const { linhas, ignoradas } = parseNubank(CSV)
    expect(linhas).toHaveLength(16)
    expect(ignoradas).toBe(1) // a linha "3034,48"
  })

  it('separa título original, base e parcela k/n', () => {
    const { linhas } = parseNubank(CSV)
    const shopee = linhas.find(l => l.tituloOriginal.startsWith('Shopee'))!
    expect(shopee.tituloOriginal).toBe('Shopee *Shopfavs - Parcela 2/12')
    expect(shopee.tituloBase).toBe('Shopee *Shopfavs')
    expect(shopee.parcelaAtual).toBe(2)
    expect(shopee.parcelaTotal).toBe(12)
    expect(shopee.valorCentavos).toBe(6457)
    expect(shopee.dataCompra).toBe('2026-12-07')
  })

  it('a soma das parcelas bate com o total informado (3034,48)', () => {
    const { linhas } = parseNubank(CSV)
    const soma = linhas.reduce((s, l) => s + l.valorCentavos, 0)
    expect(soma).toBe(303448)
  })

  it('título sem sufixo de parcela vira 1/1', () => {
    const { linhas } = parseNubank('date,title,amount\n2026-12-07,Padaria,"12,50"')
    expect(linhas[0]).toMatchObject({ tituloBase: 'Padaria', parcelaAtual: 1, parcelaTotal: 1 })
  })
})
