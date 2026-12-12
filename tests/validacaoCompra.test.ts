import { describe, expect, it } from 'vitest'
import { validarDadosCompra } from '../server/utils/validacaoCompra'

const base = {
  descricao: 'Mercado',
  categoriaId: 1,
  valorTotalCentavos: 31240,
  numParcelas: 1,
  faturaId: 1,
}

describe('validarDadosCompra', () => {
  it('aceita dados válidos e normaliza descrição; dataCompra opcional vira null', () => {
    const r = validarDadosCompra({ ...base, descricao: '  Mercado  ' })
    expect(r.valido).toBe(true)
    if (r.valido) {
      expect(r.dados.descricao).toBe('Mercado')
      expect(r.dados.dataCompra).toBe(null)
    }
  })

  it('aceita dataCompra YYYY-MM-DD', () => {
    const r = validarDadosCompra({ ...base, dataCompra: '2026-11-20' })
    expect(r.valido && r.dados.dataCompra).toBe('2026-11-20')
  })

  it('rejeita descrição vazia', () => {
    expect(validarDadosCompra({ ...base, descricao: '  ' }).valido).toBe(false)
  })

  it('rejeita valor <= 0 ou não inteiro', () => {
    expect(validarDadosCompra({ ...base, valorTotalCentavos: 0 }).valido).toBe(false)
    expect(validarDadosCompra({ ...base, valorTotalCentavos: 10.5 }).valido).toBe(false)
  })

  it('rejeita parcelas fora de 1–24', () => {
    expect(validarDadosCompra({ ...base, numParcelas: 0 }).valido).toBe(false)
    expect(validarDadosCompra({ ...base, numParcelas: 25 }).valido).toBe(false)
  })

  it('rejeita categoria/fatura ausentes', () => {
    expect(validarDadosCompra({ ...base, categoriaId: 0 }).valido).toBe(false)
    expect(validarDadosCompra({ ...base, faturaId: 0 }).valido).toBe(false)
  })

  it('rejeita dataCompra mal formatada', () => {
    expect(validarDadosCompra({ ...base, dataCompra: '20/11/2026' }).valido).toBe(false)
  })
})
