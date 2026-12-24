import { describe, expect, it } from 'vitest'
import { validarDadosContaFixa } from '../server/utils/validacaoContaFixa'

describe('validarDadosContaFixa', () => {
  it('aceita dados válidos e normaliza (trim na descrição)', () => {
    const r = validarDadosContaFixa({ descricao: '  Aluguel  ', valorPadraoCentavos: 180000, diaVencimento: 10 })
    expect(r.valido).toBe(true)
    if (r.valido) {
      expect(r.dados.descricao).toBe('Aluguel')
      expect(r.dados.categoriaId).toBeNull()
    }
  })

  it('aceita categoria opcional', () => {
    const r = validarDadosContaFixa({ descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20, categoriaId: 3 })
    expect(r.valido).toBe(true)
    if (r.valido) expect(r.dados.categoriaId).toBe(3)
  })

  it('rejeita descrição vazia', () => {
    const r = validarDadosContaFixa({ descricao: '   ', valorPadraoCentavos: 1000, diaVencimento: 10 })
    expect(r.valido).toBe(false)
  })

  it('rejeita valor <= 0 ou não inteiro', () => {
    expect(validarDadosContaFixa({ descricao: 'A', valorPadraoCentavos: 0, diaVencimento: 10 }).valido).toBe(false)
    expect(validarDadosContaFixa({ descricao: 'A', valorPadraoCentavos: 10.5, diaVencimento: 10 }).valido).toBe(false)
  })

  it('rejeita dia fora de 1–31', () => {
    expect(validarDadosContaFixa({ descricao: 'A', valorPadraoCentavos: 1000, diaVencimento: 0 }).valido).toBe(false)
    expect(validarDadosContaFixa({ descricao: 'A', valorPadraoCentavos: 1000, diaVencimento: 32 }).valido).toBe(false)
  })

  it('rejeita categoria inválida quando presente', () => {
    expect(validarDadosContaFixa({ descricao: 'A', valorPadraoCentavos: 1000, diaVencimento: 10, categoriaId: 0 }).valido).toBe(false)
  })
})
