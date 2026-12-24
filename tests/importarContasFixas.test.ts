import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { contaFixa } from '../server/db/schema'
import { importarContasFixas, parseContasCsv } from '../server/utils/importarContasFixas'
import { criarDbDeTeste } from './helpers/db'

describe('parseContasCsv', () => {
  it('lê descricao;valor;data_vencimento (dia como número)', () => {
    expect(parseContasCsv('Aluguel;1800,00;10\nLuz;210,00;20')).toEqual([
      { descricao: 'Aluguel', valorPadraoCentavos: 180000, diaVencimento: 10 },
      { descricao: 'Luz', valorPadraoCentavos: 21000, diaVencimento: 20 },
    ])
  })

  it('ignora cabeçalho e linhas em branco', () => {
    const csv = 'descricao;valor;data_vencimento\n\nInternet;99,90;5\n\n'
    expect(parseContasCsv(csv)).toEqual([
      { descricao: 'Internet', valorPadraoCentavos: 9990, diaVencimento: 5 },
    ])
  })

  it('aceita valor com milhar e vencimento como data completa ou DD/MM', () => {
    expect(parseContasCsv('Aluguel;1.800,00;2026-12-25')[0]).toEqual({
      descricao: 'Aluguel', valorPadraoCentavos: 180000, diaVencimento: 25,
    })
    expect(parseContasCsv('Condomínio;450;15/12')[0]).toEqual({
      descricao: 'Condomínio', valorPadraoCentavos: 45000, diaVencimento: 15,
    })
  })

  it('lança erro em linha malformada', () => {
    expect(() => parseContasCsv('Aluguel;abc;10')).toThrow()
    expect(() => parseContasCsv('Aluguel;1800,00;99')).toThrow() // dia fora de 1–31
    expect(() => parseContasCsv('Aluguel;1800,00')).toThrow() // sem 3 colunas
    expect(() => parseContasCsv('Aluguel;0,00;10')).toThrow() // valor <= 0
  })
})

describe('importarContasFixas', () => {
  it('cria templates novos', () => {
    const db = criarDbDeTeste()
    const r = importarContasFixas(db, parseContasCsv('Aluguel;1800,00;10\nLuz;210,00;20'))
    expect(r).toEqual({ novas: 2, atualizadas: 0, total: 2 })
    expect(db.select().from(contaFixa).all()).toHaveLength(2)
  })

  it('é idempotente: reimportar atualiza o template existente (vínculo por descrição)', () => {
    const db = criarDbDeTeste()
    importarContasFixas(db, parseContasCsv('Aluguel;1800,00;10'))
    const r = importarContasFixas(db, parseContasCsv('Aluguel;1850,00;12'))
    expect(r).toEqual({ novas: 0, atualizadas: 1, total: 1 })

    const linhas = db.select().from(contaFixa).where(eq(contaFixa.descricao, 'Aluguel')).all()
    expect(linhas).toHaveLength(1) // não duplicou
    expect(linhas[0]!.valorPadraoCentavos).toBe(185000) // valor-padrão atualizado
    expect(linhas[0]!.diaVencimento).toBe(12) // dia atualizado
  })
})
