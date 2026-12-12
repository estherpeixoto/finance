import { describe, expect, it } from 'vitest'
import { fatura as faturaTable } from '../server/db/schema'
import { faturaAberta, proximaFatura, statusFatura } from '../server/utils/fatura'
import { criarDbDeTeste, inserirCartao } from './helpers/db'

describe('statusFatura', () => {
  it("'paga' quando paga_em preenchido (independe das datas)", () => {
    expect(
      statusFatura({ pagaEm: '2026-11-25', dataFechamento: '2026-11-15' }, '2026-12-01'),
    ).toBe('paga')
  })

  it("'aberta' quando data_fechamento >= hoje", () => {
    expect(statusFatura({ pagaEm: null, dataFechamento: '2026-12-15' }, '2026-11-20')).toBe(
      'aberta',
    )
  })

  it("borda: data_fechamento == hoje é 'aberta'", () => {
    expect(statusFatura({ pagaEm: null, dataFechamento: '2026-11-20' }, '2026-11-20')).toBe(
      'aberta',
    )
  })

  it("'fechada' quando data_fechamento < hoje e não paga", () => {
    expect(statusFatura({ pagaEm: null, dataFechamento: '2026-11-15' }, '2026-11-20')).toBe(
      'fechada',
    )
  })
})

describe('faturaAberta', () => {
  it('cria a fatura quando não existe (exemplo do modelo: fecha 15, vence 25, hoje 20/11)', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })

    const f = faturaAberta(db, cartao.id, '2026-11-20')
    expect(f.dataFechamento).toBe('2026-12-15')
    expect(f.dataVencimento).toBe('2026-12-25')
    expect(f.mesReferencia).toBe('2026-12')
    expect(statusFatura(f, '2026-11-20')).toBe('aberta')
  })

  it('reusa a fatura existente e é idempotente (não duplica)', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db)

    const a = faturaAberta(db, cartao.id, '2026-11-20')
    const b = faturaAberta(db, cartao.id, '2026-11-20')
    expect(b.id).toBe(a.id)

    const todas = db.select().from(faturaTable).all()
    expect(todas).toHaveLength(1)
  })

  it('hoje = dia do fechamento → a fatura que fecha hoje ainda é a aberta', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })

    const f = faturaAberta(db, cartao.id, '2026-11-15')
    expect(f.dataFechamento).toBe('2026-11-15')
    expect(f.dataVencimento).toBe('2026-11-25')
    expect(f.mesReferencia).toBe('2026-11')
  })

  it('vencimento cai em mês diferente do fechamento (fecha 25, vence 5)', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 25, diaVencimento: 5 })

    const f = faturaAberta(db, cartao.id, '2026-11-20')
    expect(f.dataFechamento).toBe('2026-11-25')
    expect(f.dataVencimento).toBe('2026-12-05')
    expect(f.mesReferencia).toBe('2026-12')
  })

  it('dia 31 em mês curto → recorta para o último dia (fevereiro)', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 31, diaVencimento: 10 })

    const f = faturaAberta(db, cartao.id, '2026-02-01')
    expect(f.dataFechamento).toBe('2026-02-28')
    expect(f.dataVencimento).toBe('2026-03-10')
  })
})

describe('proximaFatura', () => {
  it('cria a fatura do mês seguinte a partir da aberta', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })

    const aberta = faturaAberta(db, cartao.id, '2026-11-20') // 2026-12
    const prox = proximaFatura(db, aberta)
    expect(prox.dataFechamento).toBe('2027-01-15')
    expect(prox.dataVencimento).toBe('2027-01-25')
    expect(prox.mesReferencia).toBe('2027-01')
  })

  it('reusa a fatura seguinte se já existir', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db)

    const aberta = faturaAberta(db, cartao.id, '2026-11-20')
    const a = proximaFatura(db, aberta)
    const b = proximaFatura(db, aberta)
    expect(b.id).toBe(a.id)
  })

  it('encadeia várias vezes atravessando a virada de ano', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })

    let f = faturaAberta(db, cartao.id, '2026-11-20') // 2026-12
    f = proximaFatura(db, f) // 2027-01
    f = proximaFatura(db, f) // 2027-02
    expect(f.mesReferencia).toBe('2027-02')
    expect(f.dataFechamento).toBe('2027-02-15')
  })
})
