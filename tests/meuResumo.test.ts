import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { fatura as faturaTable, parcela as parcelaTable, pessoa as pessoaTable } from '../server/db/schema'
import { arquivarCompra, criarCompra } from '../server/utils/compra'
import { contasDoMes } from '../server/utils/contaFixa'
import { criarDivisao, totaisPorPessoa } from '../server/utils/divisao'
import { criarDivisaoConta, totaisPorPessoaContas } from '../server/utils/divisaoConta'
import { faturaAberta } from '../server/utils/fatura'
import { meuResumo } from '../server/utils/meuResumo'
import { criarDbDeTeste, inserirCartao, inserirCategoria, inserirContaFixa, type DbDeTeste } from './helpers/db'

const MES_ATUAL = '2026-12'

function inserirPessoa(db: DbDeTeste, nome: string): number {
  return db.insert(pessoaTable).values({ nome }).returning().get().id
}

function compraNaFatura(db: DbDeTeste, cartaoId: number, catId: number, faturaId: number, descricao: string, valor: number) {
  const compra = criarCompra(db, {
    descricao,
    categoriaId: catId,
    valorTotalCentavos: valor,
    numParcelas: 1,
    faturaId,
    dataCompra: null,
  })
  const parcelaId = db.select().from(parcelaTable).where(eq(parcelaTable.compraId, compra.id)).get()!.id
  return { compra, parcelaId }
}

describe('meuResumo', () => {
  it('soma tudo que devo (faturas + contas em aberto) menos o que tenho a receber', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db)
    const cat = inserirCategoria(db, 'Outros')
    const x = inserirPessoa(db, 'X')

    // Fatura de novembro PAGA (criada primeiro, senão `faturaAberta` devolveria a de
    // dezembro): C dividida. Não entra no "devo", mas o a receber dela conta.
    const nov = faturaAberta(db, cartao.id, '2026-11-01')
    const c = compraNaFatura(db, cartao.id, cat.id, nov.id, 'C', 7000)
    criarDivisao(db, c.parcelaId, { pessoaId: x, valorCentavos: 3000 })
    db.update(faturaTable).set({ pagaEm: '2026-11-15' }).where(eq(faturaTable.id, nov.id)).run()

    // Fatura de dezembro (não paga): A dividida, B não dividida.
    const dez = faturaAberta(db, cartao.id, '2026-12-01')
    expect(dez.id).not.toBe(nov.id) // garante que são faturas distintas
    const a = compraNaFatura(db, cartao.id, cat.id, dez.id, 'A', 10000)
    criarDivisao(db, a.parcelaId, { pessoaId: x, valorCentavos: 4000 })
    compraNaFatura(db, cartao.id, cat.id, dez.id, 'B', 5000) // sem divisão (compra minha)

    // Compra arquivada: fora do devo E do a receber.
    const d = compraNaFatura(db, cartao.id, cat.id, dez.id, 'D', 9000)
    criarDivisao(db, d.parcelaId, { pessoaId: x, valorCentavos: 9000 })
    arquivarCompra(db, d.compra.id, true)

    // Contas: dez (atual) + jan (mês seguinte) entram; fev (+2) não.
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luzDez] = contasDoMes(db, '2026-12', '2026-12-01')
    criarDivisaoConta(db, luzDez!.id, { pessoaId: x, valorCentavos: 8000 })
    contasDoMes(db, '2027-01', '2027-01-01') // jan herda 8000 (entra)
    contasDoMes(db, '2027-02', '2027-02-01') // fev herda 8000 (não entra)

    const r = meuResumo(db, MES_ATUAL)

    // Devo: faturas não pagas não arquivadas (A 10000 + B 5000 = 15000)
    //     + contas não pagas até jan (dez 20000 + jan 20000 = 40000) = 55000.
    expect(r.devoCentavos).toBe(55000)

    // A receber: divisões em aberto não arquivadas (A 4000 + C 3000 = 7000, C conta mesmo paga)
    //          + contas em aberto até jan (dez 8000 + jan 8000 = 16000) = 23000.
    expect(r.aReceberCentavos).toBe(23000)

    expect(r.liquidoCentavos).toBe(32000) // 55000 − 23000

    // O "a receber" bate com o total das outras pessoas (o do topo da tela).
    const aReceberPessoas
      = totaisPorPessoa(db).reduce((s, t) => s + t.aReceberCentavos, 0)
        + totaisPorPessoaContas(db, MES_ATUAL).reduce((s, t) => s + t.aReceberCentavos, 0)
    expect(r.aReceberCentavos).toBe(aReceberPessoas)
  })

  it('sem nada lançado, tudo zero', () => {
    const db = criarDbDeTeste()
    expect(meuResumo(db, MES_ATUAL)).toEqual({ devoCentavos: 0, aReceberCentavos: 0, liquidoCentavos: 0 })
  })
})
