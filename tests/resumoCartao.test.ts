import { describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { fatura as faturaTable } from '../server/db/schema'
import { criarCompra } from '../server/utils/compra'
import { faturaAberta, limiteDisponivel, ultimosLancamentos } from '../server/utils/fatura'
import { criarDbDeTeste, inserirCartao, inserirCategoria } from './helpers/db'

function cenario() {
  const db = criarDbDeTeste()
  const cartao = inserirCartao(db, { limiteCentavos: 100000, diaFechamento: 15, diaVencimento: 25 })
  const categoria = inserirCategoria(db)
  const aberta = faturaAberta(db, cartao.id, '2026-11-20') // mesRef 2026-12
  return { db, cartao, categoria, aberta }
}

describe('limiteDisponivel', () => {
  it('sem parcelas, é o limite total', () => {
    const { db, cartao } = cenario()
    expect(limiteDisponivel(db, cartao.id)).toBe(100000)
  })

  it('desconta as parcelas de faturas não pagas', () => {
    const { db, cartao, categoria, aberta } = cenario()
    // 30000 em 3x → distribui 10000 por fatura (aberta + 2 seguintes, todas não pagas).
    criarCompra(db, {
      descricao: 'Fone',
      categoriaId: categoria.id,
      valorTotalCentavos: 30000,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    expect(limiteDisponivel(db, cartao.id)).toBe(70000)
  })

  it('não desconta parcelas de fatura paga', () => {
    const { db, cartao, categoria, aberta } = cenario()
    criarCompra(db, {
      descricao: 'Mercado',
      categoriaId: categoria.id,
      valorTotalCentavos: 25000,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    db.update(faturaTable).set({ pagaEm: '2026-12-25' }).where(eq(faturaTable.id, aberta.id)).run()
    expect(limiteDisponivel(db, cartao.id)).toBe(100000)
  })
})

describe('ultimosLancamentos', () => {
  it('devolve as compras mais recentes primeiro, com a categoria', () => {
    const { db, categoria, aberta, cartao } = cenario()
    criarCompra(db, {
      descricao: 'Primeira',
      categoriaId: categoria.id,
      valorTotalCentavos: 1000,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    criarCompra(db, {
      descricao: 'Segunda',
      categoriaId: categoria.id,
      valorTotalCentavos: 240000,
      numParcelas: 12,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const lancamentos = ultimosLancamentos(db, cartao.id, 5)
    expect(lancamentos.map(l => l.descricao)).toEqual(['Segunda', 'Primeira'])
    expect(lancamentos[0]).toMatchObject({
      descricao: 'Segunda',
      categoria: 'Alimentação',
      numParcelas: 12,
      valorTotalCentavos: 240000,
    })
  })

  it('respeita o limite', () => {
    const { db, categoria, aberta, cartao } = cenario()
    for (let i = 0; i < 4; i++) {
      criarCompra(db, {
        descricao: `Compra ${i}`,
        categoriaId: categoria.id,
        valorTotalCentavos: 1000,
        numParcelas: 1,
        faturaId: aberta.id,
        dataCompra: null,
      })
    }
    expect(ultimosLancamentos(db, cartao.id, 2)).toHaveLength(2)
  })
})
