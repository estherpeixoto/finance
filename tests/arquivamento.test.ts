import { beforeEach, describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { parcela as parcelaTable, pessoa as pessoaTable } from '../server/db/schema'
import { arquivarCompra, criarCompra } from '../server/utils/compra'
import {
  faturaAberta,
  lancamentosArquivadosDaFatura,
  lancamentosDaFatura,
  limiteDisponivel,
  totalFatura,
} from '../server/utils/fatura'
import { criarDivisao, totaisPorPessoa } from '../server/utils/divisao'
import { criarDbDeTeste, inserirCartao, inserirCategoria } from './helpers/db'

type Db = ReturnType<typeof criarDbDeTeste>

// Cria um lançamento de 1 parcela na fatura aberta e devolve ids úteis.
function montarCompra(db: Db, cartaoId: number, catId: number, valorCentavos: number, descricao: string) {
  const fatura = faturaAberta(db, cartaoId, '2026-12-01')
  const compra = criarCompra(db, {
    descricao,
    categoriaId: catId,
    valorTotalCentavos: valorCentavos,
    numParcelas: 1,
    faturaId: fatura.id,
    dataCompra: null,
  })
  const parcela = db.select().from(parcelaTable).where(eq(parcelaTable.compraId, compra.id)).get()!
  return { faturaId: fatura.id, compraId: compra.id, parcelaId: parcela.id }
}

describe('arquivamento de lançamentos (soft delete)', () => {
  let db: Db
  let cartaoId: number
  let catId: number

  beforeEach(() => {
    db = criarDbDeTeste()
    cartaoId = inserirCartao(db, { limiteCentavos: 500000 }).id
    catId = inserirCategoria(db, 'Outros').id
  })

  it('arquivar tira a compra do total, dos lançamentos ativos e do limite', () => {
    const a = montarCompra(db, cartaoId, catId, 10000, 'Mercado')
    const b = montarCompra(db, cartaoId, catId, 25000, 'Farmácia')
    expect(a.faturaId).toBe(b.faturaId)

    expect(totalFatura(db, a.faturaId)).toBe(35000)
    expect(limiteDisponivel(db, cartaoId)).toBe(500000 - 35000)

    arquivarCompra(db, b.compraId, true)

    expect(totalFatura(db, a.faturaId)).toBe(10000)
    expect(limiteDisponivel(db, cartaoId)).toBe(500000 - 10000)

    const ativos = lancamentosDaFatura(db, a.faturaId)
    expect(ativos.map(l => l.compraId)).toEqual([a.compraId])

    const arquivados = lancamentosArquivadosDaFatura(db, a.faturaId)
    expect(arquivados.map(l => l.compraId)).toEqual([b.compraId])
    expect(arquivados[0]!.valorCentavos).toBe(25000)
  })

  it('desarquivar reverte: volta ao total e some dos arquivados', () => {
    const { faturaId, compraId } = montarCompra(db, cartaoId, catId, 10000, 'Mercado')

    arquivarCompra(db, compraId, true)
    expect(totalFatura(db, faturaId)).toBe(0)
    expect(lancamentosArquivadosDaFatura(db, faturaId)).toHaveLength(1)

    arquivarCompra(db, compraId, false)
    expect(totalFatura(db, faturaId)).toBe(10000)
    expect(lancamentosArquivadosDaFatura(db, faturaId)).toHaveLength(0)
    expect(lancamentosDaFatura(db, faturaId)).toHaveLength(1)
  })

  it('o caso do estorno: linha negativa arquivada corrige o total para o positivo', () => {
    // Nubank lança "pagamento recebido" como estorno negativo, que entra na fatura
    // e deixa o total menor que o real. Arquivar essa linha restaura o total.
    const compra = montarCompra(db, cartaoId, catId, 20000, 'Compra')
    const estorno = montarCompra(db, cartaoId, catId, -5000, 'Pagamento recebido')

    expect(totalFatura(db, compra.faturaId)).toBe(15000) // negativado pelo estorno

    arquivarCompra(db, estorno.compraId, true)

    expect(totalFatura(db, compra.faturaId)).toBe(20000) // corrigido
    expect(limiteDisponivel(db, cartaoId)).toBe(500000 - 20000)
  })

  it('arquivar não conta a divisão da compra no a receber da pessoa', () => {
    const { parcelaId, compraId } = montarCompra(db, cartaoId, catId, 10000, 'Jantar')
    criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 4000 })

    const pessoaId = db.select().from(pessoaTable).where(eq(pessoaTable.nome, 'João')).get()!.id
    expect(totaisPorPessoa(db).find(t => t.pessoaId === pessoaId)!.aReceberCentavos).toBe(4000)

    arquivarCompra(db, compraId, true)
    expect(totaisPorPessoa(db).find(t => t.pessoaId === pessoaId)!.aReceberCentavos).toBe(0)

    arquivarCompra(db, compraId, false)
    expect(totaisPorPessoa(db).find(t => t.pessoaId === pessoaId)!.aReceberCentavos).toBe(4000)
  })

  it('erro ao arquivar compra inexistente', () => {
    expect(() => arquivarCompra(db, 999, true)).toThrow(/não encontrada/)
  })
})
