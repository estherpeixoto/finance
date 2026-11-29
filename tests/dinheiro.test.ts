import { describe, expect, it } from 'vitest'
import { formatarBRL, parseBRL } from '../app/utils/dinheiro'

describe('formatarBRL', () => {
  it('formata centavos em Real (pt-BR)', () => {
    expect(formatarBRL(0)).toBe('R$ 0,00')
    expect(formatarBRL(1)).toBe('R$ 0,01')
    expect(formatarBRL(100)).toBe('R$ 1,00')
    expect(formatarBRL(123456)).toBe('R$ 1.234,56')
    expect(formatarBRL(100000000)).toBe('R$ 1.000.000,00')
  })
})

describe('parseBRL', () => {
  it('converte texto pt-BR em centavos inteiros', () => {
    expect(parseBRL('10')).toBe(1000)
    expect(parseBRL('0,01')).toBe(1)
    expect(parseBRL('1234,5')).toBe(123450)
    expect(parseBRL('1.234,56')).toBe(123456)
    expect(parseBRL('R$ 1.234,56')).toBe(123456)
    expect(parseBRL('R$ 1.000.000,00')).toBe(100000000)
  })

  it('entrada vazia ou inválida vira 0', () => {
    expect(parseBRL('')).toBe(0)
    expect(parseBRL('abc')).toBe(0)
    expect(parseBRL('R$')).toBe(0)
    expect(parseBRL('-')).toBe(0)
  })

  it('arredonda para o centavo mais próximo', () => {
    expect(parseBRL('1,005')).toBe(101)
    expect(parseBRL('1,004')).toBe(100)
  })
})

describe('ida e volta', () => {
  it('parseBRL(formatarBRL(x)) === x', () => {
    for (const centavos of [0, 1, 100, 999, 123456, 100000000]) {
      expect(parseBRL(formatarBRL(centavos))).toBe(centavos)
    }
  })
})
