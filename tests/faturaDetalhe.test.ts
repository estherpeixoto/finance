import { describe, expect, it } from 'vitest'
import { criarCompra } from '../server/utils/compra'
import { faturaAberta, lancamentosDaFatura, totalFatura } from '../server/utils/fatura'
import { criarDbDeTeste, inserirCartao, inserirCategoria } from './helpers/db'

function cenario() {
  const db = criarDbDeTeste()
  const cartao = inserirCartao(db, { diaFechamento: 15, diaVencimento: 25 })
  const categoria = inserirCategoria(db)
  const aberta = faturaAberta(db, cartao.id, '2026-11-20') // mesRef 2026-12
  return { db, cartao, categoria, aberta }
}

describe('totalFatura', () => {
  it('é 0 quando a fatura não tem parcelas', () => {
    const { db, aberta } = cenario()
    expect(totalFatura(db, aberta.id)).toBe(0)
  })

  it('soma as parcelas de várias compras na mesma fatura', () => {
    const { db, categoria, aberta } = cenario()
    criarCompra(db, {
      descricao: 'Mercado',
      categoriaId: categoria.id,
      valorTotalCentavos: 5000,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    criarCompra(db, {
      descricao: 'Farmácia',
      categoriaId: categoria.id,
      valorTotalCentavos: 1234,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    expect(totalFatura(db, aberta.id)).toBe(6234)
  })

  it('conta só a parcela daquela fatura numa compra parcelada', () => {
    const { db, categoria, aberta } = cenario()
    // 100 em 3x → 34 na fatura aberta; 33 e 33 nas seguintes.
    criarCompra(db, {
      descricao: 'Fone',
      categoriaId: categoria.id,
      valorTotalCentavos: 100,
      numParcelas: 3,
      faturaId: aberta.id,
      dataCompra: null,
    })
    expect(totalFatura(db, aberta.id)).toBe(34)
  })
})

describe('lancamentosDaFatura', () => {
  it('devolve os campos da parcela com a compra e a categoria', () => {
    const { db, categoria, aberta } = cenario()
    criarCompra(db, {
      descricao: 'Notebook',
      categoriaId: categoria.id,
      valorTotalCentavos: 120000,
      numParcelas: 12,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const lancamentos = lancamentosDaFatura(db, aberta.id)
    expect(lancamentos).toHaveLength(1)
    const l = lancamentos[0]!
    expect(l.descricao).toBe('Notebook')
    expect(l.categoria).toBe('Alimentação')
    expect(l.numero).toBe(1)
    expect(l.numParcelas).toBe(12)
    expect(l.valorCentavos).toBe(10000)
  })

  it('ordena por compra e por número da parcela', () => {
    const { db, categoria, aberta } = cenario()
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
      valorTotalCentavos: 2000,
      numParcelas: 1,
      faturaId: aberta.id,
      dataCompra: null,
    })
    const descricoes = lancamentosDaFatura(db, aberta.id).map(l => l.descricao)
    expect(descricoes).toEqual(['Primeira', 'Segunda'])
  })
})
