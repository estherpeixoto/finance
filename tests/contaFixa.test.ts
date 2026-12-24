import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { contaFixa as contaFixaTable, contaMensal as contaMensalTable } from '../server/db/schema'
import {
  contasDoMes,
  dataVencimentoNoMes,
  statusContaMensal,
  totaisDoMes,
} from '../server/utils/contaFixa'
import { criarDbDeTeste, inserirContaFixa } from './helpers/db'

describe('statusContaMensal', () => {
  it("'paga' quando paga_em preenchido (independe da data)", () => {
    expect(statusContaMensal({ pagaEm: '2026-12-20', dataVencimento: '2026-12-10' }, '2026-12-22')).toBe('paga')
  })
  it("'vencida' quando data_vencimento < hoje e não paga", () => {
    expect(statusContaMensal({ pagaEm: null, dataVencimento: '2026-12-20' }, '2026-12-22')).toBe('vencida')
  })
  it("'a vencer' quando data_vencimento >= hoje", () => {
    expect(statusContaMensal({ pagaEm: null, dataVencimento: '2026-12-25' }, '2026-12-22')).toBe('a vencer')
  })
  it("borda: data_vencimento == hoje é 'a vencer'", () => {
    expect(statusContaMensal({ pagaEm: null, dataVencimento: '2026-12-22' }, '2026-12-22')).toBe('a vencer')
  })
})

describe('dataVencimentoNoMes', () => {
  it('dia normal dentro do mês', () => {
    expect(dataVencimentoNoMes('2026-12', 10)).toBe('2026-12-10')
  })
  it('dia 31 em mês curto recorta para o último dia (fevereiro)', () => {
    expect(dataVencimentoNoMes('2026-02', 31)).toBe('2026-02-28')
  })
})

describe('contasDoMes', () => {
  it('materializa a ocorrência do mês com valor padrão e vencimento do dia', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })

    const contas = contasDoMes(db, '2026-12', '2026-12-22')
    expect(contas).toHaveLength(1)
    expect(contas[0]!.descricao).toBe('Luz')
    expect(contas[0]!.valorCentavos).toBe(20000)
    expect(contas[0]!.dataVencimento).toBe('2026-12-20')
    expect(contas[0]!.status).toBe('vencida') // 20 < 22
  })

  it('é idempotente (não duplica) e preserva o valor editado do mês', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Água', valorPadraoCentavos: 9000, diaVencimento: 15 })

    const a = contasDoMes(db, '2026-12', '2026-12-01')
    expect(a).toHaveLength(1)

    // Edita o valor da ocorrência deste mês.
    db.update(contaMensalTable).set({ valorCentavos: 11500 }).where(eq(contaMensalTable.id, a[0]!.id)).run()

    const b = contasDoMes(db, '2026-12', '2026-12-01')
    expect(b).toHaveLength(1) // não recriou
    expect(b[0]!.valorCentavos).toBe(11500) // não sobrescreveu com o padrão
    expect(db.select().from(contaMensalTable).all()).toHaveLength(1)
  })

  it('ignora contas arquivadas (pausadas)', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Ativa', diaVencimento: 10 })
    inserirContaFixa(db, { descricao: 'Pausada', diaVencimento: 10, arquivadaEm: '2026-12-01' })

    const contas = contasDoMes(db, '2026-12', '2026-12-22')
    expect(contas.map(c => c.descricao)).toEqual(['Ativa'])
  })

  it('ordena por data de vencimento', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Internet', diaVencimento: 25 })
    inserirContaFixa(db, { descricao: 'Condomínio', diaVencimento: 5 })

    const contas = contasDoMes(db, '2026-12', '2026-12-01')
    expect(contas.map(c => c.descricao)).toEqual(['Condomínio', 'Internet'])
  })

  it('mês novo gera ocorrência nova (independente dos outros meses)', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Aluguel', valorPadraoCentavos: 180000, diaVencimento: 10 })

    contasDoMes(db, '2026-12', '2026-12-22')
    const jan = contasDoMes(db, '2027-01', '2027-01-01')
    expect(jan[0]!.dataVencimento).toBe('2027-01-10')
    expect(db.select().from(contaMensalTable).all()).toHaveLength(2)
  })

  it('mês passado não cria ocorrências retroativas (só lê o que existe)', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Aluguel', diaVencimento: 10 })

    // Hoje é dezembro; abrir novembro não deve inventar dívida retroativa.
    const nov = contasDoMes(db, '2026-11', '2026-12-22')
    expect(nov).toEqual([])
    expect(db.select().from(contaMensalTable).all()).toHaveLength(0)
  })

  it('ocorrência já existente continua visível mesmo após arquivar a conta', () => {
    const db = criarDbDeTeste()
    const cf = inserirContaFixa(db, { descricao: 'Internet', diaVencimento: 10 })
    contasDoMes(db, '2026-12', '2026-12-22') // materializa dezembro

    // Arquivar pausa a geração, mas não apaga a dívida que já existe.
    db.update(contaFixaTable).set({ arquivadaEm: '2026-12-23' }).where(eq(contaFixaTable.id, cf.id)).run()

    const dez = contasDoMes(db, '2026-12', '2026-12-24')
    expect(dez.map(c => c.descricao)).toEqual(['Internet']) // ainda aparece
    const jan = contasDoMes(db, '2027-01', '2026-12-24')
    expect(jan).toEqual([]) // futuro: arquivada não gera mais
  })
})

describe('totaisDoMes', () => {
  it('soma total, pago (só com paga_em) e falta', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'A', valorPadraoCentavos: 10000, diaVencimento: 10 })
    inserirContaFixa(db, { descricao: 'B', valorPadraoCentavos: 25000, diaVencimento: 20 })

    const contas = contasDoMes(db, '2026-12', '2026-12-01')
    // Marca a primeira como paga.
    db.update(contaMensalTable).set({ pagaEm: '2026-12-05' }).where(eq(contaMensalTable.id, contas[0]!.id)).run()

    const t = totaisDoMes(contasDoMes(db, '2026-12', '2026-12-01'))
    expect(t.totalCentavos).toBe(35000)
    expect(t.pagoCentavos).toBe(10000)
    expect(t.faltaCentavos).toBe(25000)
  })
})
