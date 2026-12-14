import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { describe, expect, it } from 'vitest'
import {
  lerPlanilhaItau,
  parseItau,
  parseValorDecimal,
  serialParaData,
} from '../server/utils/importadores/itau'

const FIXTURE = fileURLToPath(new URL('./fixtures/itau-exemplo.xlsx', import.meta.url))
const bytes = () => new Uint8Array(readFileSync(FIXTURE))

describe('parseValorDecimal', () => {
  it('converte decimais em centavos inteiros', () => {
    expect(parseValorDecimal('463.15')).toBe(46315)
    expect(parseValorDecimal('-494.36')).toBe(-49436)
    expect(parseValorDecimal('0')).toBe(0)
    expect(parseValorDecimal('10')).toBe(1000)
    expect(parseValorDecimal('10.5')).toBe(1050)
  })

  it('arredonda representações float cruas do Excel', () => {
    expect(parseValorDecimal('463.149999999999')).toBe(46315)
    expect(parseValorDecimal('-31.210000000001')).toBe(-3121)
  })

  it('devolve null para lixo', () => {
    expect(parseValorDecimal('abc')).toBeNull()
    expect(parseValorDecimal('')).toBeNull()
  })
})

describe('serialParaData', () => {
  it('converte serial do Excel em YYYY-MM-DD', () => {
    expect(serialParaData(46363)).toBe('2026-12-07')
    expect(serialParaData(46259)).toBe('2026-08-25')
    expect(serialParaData(46397)).toBe('2027-01-10')
  })

  it('rejeita serial inválido', () => {
    expect(serialParaData(0)).toBeNull()
    expect(serialParaData(Number.NaN)).toBeNull()
  })
})

describe('parseItau (planilha real)', () => {
  it('lê só as transações, com parcela em coluna própria e valor em centavos', () => {
    const r = lerPlanilhaItau(bytes())

    expect(r.linhas).toHaveLength(2)

    const parcelada = r.linhas.find(l => l.tituloOriginal.startsWith('LOJA EXEMPLO'))!
    expect(parcelada.tituloBase).toBe('LOJA EXEMPLO * COMPRA SP')
    expect(parcelada.dataCompra).toBe('2026-08-25')
    expect(parcelada.valorCentavos).toBe(46315)
    expect(parcelada.parcelaAtual).toBe(5)
    expect(parcelada.parcelaTotal).toBe(6)

    // "Pagamento Boleto": valor negativo, sem parcelamento → 1/1.
    const pgto = r.linhas.find(l => l.tituloOriginal === 'Pagamento Boleto')!
    expect(pgto.valorCentavos).toBe(-49436)
    expect(pgto.dataCompra).toBe('2026-12-07')
    expect(pgto.parcelaAtual).toBe(1)
    expect(pgto.parcelaTotal).toBe(1)
  })

  it('detecta o vencimento da própria planilha', () => {
    expect(lerPlanilhaItau(bytes()).vencimentoDetectado).toBe('2027-01-10')
  })

  it('não inclui linhas de total/subtotal/cabeçalho', () => {
    const r = lerPlanilhaItau(bytes())
    // Subtotal (-31,21) e "Valor (parcial)" (463,15) não viram lançamento.
    expect(r.linhas.some(l => /subtotal/i.test(l.tituloOriginal))).toBe(false)
    expect(r.linhas.map(l => l.valorCentavos)).toEqual([-49436, 46315])
  })

  it('parseItau aceita o conteúdo em base64', () => {
    const base64 = Buffer.from(bytes()).toString('base64')
    const r = parseItau(base64)
    expect(r.linhas).toHaveLength(2)
    expect(r.vencimentoDetectado).toBe('2027-01-10')
  })
})
