import { describe, expect, it } from 'vitest'
import { ratear } from '../server/utils/rateio'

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
