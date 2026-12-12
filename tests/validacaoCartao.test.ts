import { describe, expect, it } from 'vitest'
import { validarDadosCartao } from '../server/utils/validacaoCartao'

const base = {
  nome: 'Nubank',
  cor: '#0B6B5C',
  limiteCentavos: 800000,
  diaFechamento: 15,
  diaVencimento: 25,
}

describe('validarDadosCartao', () => {
  it('aceita dados válidos e normaliza o nome (trim)', () => {
    const r = validarDadosCartao({ ...base, nome: '  Nubank  ' })
    expect(r.valido).toBe(true)
    if (r.valido) {
      expect(r.dados.nome).toBe('Nubank')
      expect(r.dados.limiteCentavos).toBe(800000)
    }
  })

  it('rejeita nome vazio', () => {
    expect(validarDadosCartao({ ...base, nome: '   ' }).valido).toBe(false)
  })

  it('rejeita cor fora do formato #RRGGBB', () => {
    expect(validarDadosCartao({ ...base, cor: 'verde' }).valido).toBe(false)
    expect(validarDadosCartao({ ...base, cor: '#FFF' }).valido).toBe(false)
  })

  it('rejeita limite negativo ou não inteiro', () => {
    expect(validarDadosCartao({ ...base, limiteCentavos: -1 }).valido).toBe(false)
    expect(validarDadosCartao({ ...base, limiteCentavos: 10.5 }).valido).toBe(false)
  })

  it('rejeita dias fora de 1–31', () => {
    expect(validarDadosCartao({ ...base, diaFechamento: 0 }).valido).toBe(false)
    expect(validarDadosCartao({ ...base, diaVencimento: 32 }).valido).toBe(false)
  })

  it('rejeita corpo não-objeto', () => {
    expect(validarDadosCartao(null).valido).toBe(false)
    expect(validarDadosCartao('x').valido).toBe(false)
  })
})
