import { describe, expect, it } from 'vitest'
import {
  hojeEmSaoPaulo,
  mesSeguinte,
  proximaOcorrenciaDoDia,
  ultimoDiaDoMes,
} from '../server/utils/datas'

describe('ultimoDiaDoMes', () => {
  it('trata meses de 28/29/30/31 dias', () => {
    expect(ultimoDiaDoMes(2026, 2)).toBe(28) // fevereiro comum
    expect(ultimoDiaDoMes(2028, 2)).toBe(29) // fevereiro bissexto
    expect(ultimoDiaDoMes(2026, 4)).toBe(30) // abril
    expect(ultimoDiaDoMes(2026, 1)).toBe(31) // janeiro
    expect(ultimoDiaDoMes(2026, 12)).toBe(31) // dezembro
  })
})

describe('proximaOcorrenciaDoDia', () => {
  it('mesmo mês quando o dia ainda não passou', () => {
    expect(proximaOcorrenciaDoDia(25, '2026-11-20')).toBe('2026-11-25')
  })

  it('pula para o mês seguinte quando o dia já passou', () => {
    expect(proximaOcorrenciaDoDia(15, '2026-11-20')).toBe('2026-12-15')
  })

  it('hoje = o próprio dia: inclusive devolve hoje, exclusive pula', () => {
    expect(proximaOcorrenciaDoDia(15, '2026-11-15')).toBe('2026-11-15')
    expect(proximaOcorrenciaDoDia(15, '2026-11-15', { inclusive: false })).toBe(
      '2026-12-15',
    )
  })

  it('dia inexistente no mês → último dia do mês', () => {
    expect(proximaOcorrenciaDoDia(31, '2026-02-01')).toBe('2026-02-28') // fev comum
    expect(proximaOcorrenciaDoDia(31, '2028-02-01')).toBe('2028-02-29') // fev bissexto
    expect(proximaOcorrenciaDoDia(31, '2026-04-01')).toBe('2026-04-30') // abril
  })

  it('virada de ano (dezembro → janeiro)', () => {
    expect(proximaOcorrenciaDoDia(15, '2026-12-20')).toBe('2027-01-15')
    expect(proximaOcorrenciaDoDia(5, '2026-12-31')).toBe('2027-01-05')
  })
})

describe('mesSeguinte', () => {
  it('avança um mês e vira o ano em dezembro', () => {
    expect(mesSeguinte('2026-01')).toBe('2026-02')
    expect(mesSeguinte('2026-09')).toBe('2026-10') // mantém o zero à esquerda
    expect(mesSeguinte('2026-12')).toBe('2027-01')
  })
})

describe('hojeEmSaoPaulo', () => {
  it('devolve uma data YYYY-MM-DD', () => {
    expect(hojeEmSaoPaulo()).toMatch(/^\d{4}-\d{2}-\d{2}$/)
  })
})
