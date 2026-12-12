import { describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { compra as compraTable, parcela as parcelaTable } from '../server/db/schema'
import { criarCompra, editarCompra } from '../server/utils/compra'
import { faturaAberta } from '../server/utils/fatura'
import { criarDbDeTeste, inserirCartao, inserirCategoria } from './helpers/db'

function cenario() {
  const db = criarDbDeTeste()
  const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })
  const categoria = inserirCategoria(db)
  const aberta = faturaAberta(db, cartao.id, '2026-11-20') // mesRef 2026-12
  return { db, cartao, categoria, aberta }
}

function parcelasDa(db: ReturnType<typeof criarDbDeTeste>, compraId: number) {
  return db
    .select()
    .from(parcelaTable)
    .where(eq(parcelaTable.compraId, compraId))
    .orderBy(parcelaTable.numero)
    .all()
}

describe('criarCompra', () => {
  it('à vista (1x): uma parcela na fatura escolhida, valor = total', () => {
    const { db, categoria, aberta } = cenario()
    const compra = criarCompra(db, {
      descricao: 'Mercado',
      categoriaId: categoria.id,
      valorTotalCentavos: 31240,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const parcelas = parcelasDa(db, compra.id)
    expect(parcelas).toHaveLength(1)
    expect(parcelas[0]!.valorCentavos).toBe(31240)
    expect(parcelas[0]!.faturaId).toBe(aberta.id)
  })

  it('parcelado com resto: o resto vai na parcela 1 (100 em 3x → 34/33/33)', () => {
    const { db, categoria, aberta } = cenario()
    const compra = criarCompra(db, {
      descricao: 'Fone',
      categoriaId: categoria.id,
      valorTotalCentavos: 100,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const parcelas = parcelasDa(db, compra.id)
    expect(parcelas.map(p => p.valorCentavos)).toEqual([34, 33, 33])
    // soma = total
    expect(parcelas.reduce((s, p) => s + p.valorCentavos, 0)).toBe(100)
  })

  it('distribui as parcelas por faturas seguintes distintas', () => {
    const { db, categoria, aberta } = cenario()
    const compra = criarCompra(db, {
      descricao: 'Fone',
      categoriaId: categoria.id,
      valorTotalCentavos: 90,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const faturas = parcelasDa(db, compra.id).map(p => p.faturaId)
    expect(faturas[0]).toBe(aberta.id)
    expect(new Set(faturas).size).toBe(3) // três faturas diferentes
  })
})

describe('editarCompra', () => {
  it('troca valor/parcelas e substitui as parcelas antigas', () => {
    const { db, categoria, aberta } = cenario()
    const compra = criarCompra(db, {
      descricao: 'Mercado',
      categoriaId: categoria.id,
      valorTotalCentavos: 100,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    expect(parcelasDa(db, compra.id)).toHaveLength(3)

    editarCompra(db, compra.id, {
      descricao: 'Mercado grande',
      categoriaId: categoria.id,
      valorTotalCentavos: 5000,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })

    const parcelas = parcelasDa(db, compra.id)
    expect(parcelas).toHaveLength(1)
    expect(parcelas[0]!.valorCentavos).toBe(5000)
    const row = db.select().from(compraTable).where(eq(compraTable.id, compra.id)).get()
    expect(row!.descricao).toBe('Mercado grande')
  })
})

describe('exclusão (cascade)', () => {
  it('apagar a compra remove suas parcelas', () => {
    const { db, categoria, aberta } = cenario()
    const compra = criarCompra(db, {
      descricao: 'Fone',
      categoriaId: categoria.id,
      valorTotalCentavos: 90,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    db.delete(compraTable).where(eq(compraTable.id, compra.id)).run()
    expect(parcelasDa(db, compra.id)).toHaveLength(0)
  })
})
