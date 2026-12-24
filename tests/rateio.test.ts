import { describe, expect, it } from 'vitest'
import { ratear, reescalarPartes } from '../server/utils/rateio'

describe('ratear', () => {
  it('divide exato em partes iguais', () => {
    expect(ratear(30000, 3)).toEqual([10000, 10000, 10000])
  })

  it('coloca o resto na primeira parte (soma bate com o total)', () => {
    // 29353 / 3 = 9784 com resto 1 → [9785, 9784, 9784]
    const partes = ratear(29353, 3)
    expect(partes).toEqual([9785, 9784, 9784])
    expect(partes.reduce((a, b) => a + b, 0)).toBe(29353)
  })

  it('n = 1 devolve o total inteiro', () => {
    expect(ratear(293, 1)).toEqual([293])
  })

  it('total 0 devolve zeros', () => {
    expect(ratear(0, 4)).toEqual([0, 0, 0, 0])
  })

  it('recusa n < 1', () => {
    expect(() => ratear(100, 0)).toThrow()
  })

  it('recusa total não inteiro', () => {
    expect(() => ratear(10.5, 2)).toThrow()
  })
})

describe('reescalarPartes', () => {
  it('mantém as proporções ao mudar o valor', () => {
    // 50% e 25% de 20000 → de 30000: 15000 e 7500.
    expect(reescalarPartes([10000, 5000], 20000, 30000)).toEqual([15000, 7500])
  })

  it('fecha os centavos no maior resto (meio a meio de valor ímpar)', () => {
    // Meio a meio de R$287,01: 143,505 cada → [143,51, 143,50], somando 287,01 exatos.
    const r = reescalarPartes([10500, 10500], 21000, 28701)
    expect(r).toEqual([14351, 14350])
    expect(r.reduce((a, b) => a + b, 0)).toBe(28701)
  })

  it('o total das partes nunca ultrapassa o novo valor (sobra vira sua parte)', () => {
    // Partes somam < valor de referência: a sobra continua fora das partes.
    const r = reescalarPartes([10000, 5000], 20000, 10000) // 50% + 25% de 10000
    expect(r.reduce((a, b) => a + b, 0)).toBeLessThanOrEqual(10000)
    expect(r).toEqual([5000, 2500])
  })

  it('valor de referência 0 zera as partes', () => {
    expect(reescalarPartes([100, 200], 0, 5000)).toEqual([0, 0])
  })
})
