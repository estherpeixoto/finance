import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { parcela as parcelaTable, pessoa as pessoaTable } from '../server/db/schema'
import { arquivarCompra, criarCompra } from '../server/utils/compra'
import { contasDoMes } from '../server/utils/contaFixa'
import { criarDivisao, marcarRecebido, totaisPorPessoa } from '../server/utils/divisao'
import { criarDivisaoConta, totaisPorPessoaContas } from '../server/utils/divisaoConta'
import { faturaAberta } from '../server/utils/fatura'
import { relatorioDaPessoa } from '../server/utils/relatorioPessoa'
import { criarDbDeTeste, inserirCartao, inserirCategoria, inserirContaFixa, type DbDeTeste } from './helpers/db'

const MES_ATUAL = '2026-12'

function inserirPessoa(db: DbDeTeste, nome: string): number {
  return db.insert(pessoaTable).values({ nome }).returning().get().id
}

/** Cria uma compra 1x na fatura do `hoje` e divide `valor` com a pessoa. Devolve a compra. */
function dividirCompra(db: DbDeTeste, cartaoId: number, catId: number, hoje: string, descricao: string, valorTotal: number, pessoaId: number, valor: number) {
  const fatura = faturaAberta(db, cartaoId, hoje)
  const compra = criarCompra(db, {
    descricao,
    categoriaId: catId,
    valorTotalCentavos: valorTotal,
    numParcelas: 1,
    faturaId: fatura.id,
    dataCompra: null,
  })
  const parcelaId = db.select().from(parcelaTable).where(eq(parcelaTable.compraId, compra.id)).get()!.id
  const divisao = criarDivisao(db, parcelaId, { pessoaId, valorCentavos: valor })
  return { compra, parcelaId, divisaoId: divisao.id }
}

describe('relatorioDaPessoa', () => {
  it('lança quando a pessoa não existe', () => {
    const db = criarDbDeTeste()
    expect(() => relatorioDaPessoa(db, 999, MES_ATUAL)).toThrow(/não encontrada/)
  })

  it('o total bate com totaisPorPessoa + totaisPorPessoaContas e só traz itens em aberto', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db)
    const cat = inserirCategoria(db, 'Outros')
    const maria = inserirPessoa(db, 'Maria')
    const joao = inserirPessoa(db, 'João')

    // (1) incluído: fatura do mês atual, em aberto.
    dividirCompra(db, cartao.id, cat.id, '2026-12-01', 'Jantar', 20000, maria, 10000)

    // (2) excluído: divisão já recebida.
    const recebida = dividirCompra(db, cartao.id, cat.id, '2026-12-01', 'Uber pago', 9000, maria, 5000)
    marcarRecebido(db, recebida.divisaoId, true)

    // (3) excluído: compra arquivada (dívida saiu da fatura).
    const arquivada = dividirCompra(db, cartao.id, cat.id, '2026-12-01', 'Estorno', 7000, maria, 7000)
    arquivarCompra(db, arquivada.compra.id, true)

    // (4) incluído: fatura de um mês futuro (sem corte de mês na fatura).
    dividirCompra(db, cartao.id, cat.id, '2027-03-01', 'Passagem', 6000, maria, 3000)

    // (5) incluído: conta da casa do mês atual, em aberto.
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luzDez] = contasDoMes(db, '2026-12', '2026-12-01')
    criarDivisaoConta(db, luzDez!.id, { pessoaId: maria, valorCentavos: 8000 })

    // (6) incluído (mês seguinte): materializar janeiro faz o carry-forward copiar a
    // divisão da Maria (8000); a conta do próximo mês conta como "a receber".
    contasDoMes(db, '2027-01', '2027-01-01')

    // (7) excluído (+2): fevereiro também herda 8000, mas passa do mês seguinte.
    contasDoMes(db, '2027-02', '2027-02-01')

    // (8) outra pessoa: não deve aparecer no relatório da Maria.
    dividirCompra(db, cartao.id, cat.id, '2026-12-01', 'Coisa do João', 5000, joao, 2500)

    const rel = relatorioDaPessoa(db, maria, MES_ATUAL)

    // Total esperado: 10000 (fatura dez) + 3000 (fatura mar) + 8000 (conta dez)
    // + 8000 (conta jan, mês seguinte) = 29000. (fev +2 fica de fora)
    expect(rel.totalCentavos).toBe(29000)

    // E bate exatamente com a soma das duas funções de total (a mesma da lista de pessoas).
    const totalCartao = totaisPorPessoa(db).find(t => t.pessoaId === maria)!.aReceberCentavos
    const totalConta = totaisPorPessoaContas(db, MES_ATUAL).find(t => t.pessoaId === maria)!.aReceberCentavos
    expect(rel.totalCentavos).toBe(totalCartao + totalConta)

    // Agrupado por mês, do mais antigo ao mais recente (fev/+2 não aparece).
    expect(rel.grupos.map(g => g.mesReferencia)).toEqual(['2026-12', '2027-01', '2027-03'])
    const dez = rel.grupos.find(g => g.mesReferencia === '2026-12')!
    expect(dez.subtotalCentavos).toBe(18000) // 10000 + 8000
    const jan = rel.grupos.find(g => g.mesReferencia === '2027-01')!
    expect(jan.subtotalCentavos).toBe(8000) // conta do mês seguinte
    const mar = rel.grupos.find(g => g.mesReferencia === '2027-03')!
    expect(mar.subtotalCentavos).toBe(3000)

    // Itens presentes e ausentes (por descrição).
    const descricoes = rel.grupos.flatMap(g => g.itens.map(i => i.descricao))
    expect(descricoes).toContain('Jantar')
    expect(descricoes).toContain('Passagem')
    expect(descricoes).toContain('Luz')
    expect(descricoes).not.toContain('Uber pago') // recebido
    expect(descricoes).not.toContain('Estorno') // arquivado
    expect(descricoes).not.toContain('Coisa do João') // outra pessoa
    expect(rel.grupos.flatMap(g => g.itens).filter(i => i.descricao === 'Luz')).toHaveLength(2) // dez + jan; fev (+2) fora

    // Origem e dados do item.
    const jantar = dez.itens.find(i => i.descricao === 'Jantar')!
    expect(jantar).toMatchObject({ origem: 'cartao', cartao: 'Cartão Teste', numero: 1, numParcelas: 1, valorCentavos: 10000 })
    const luz = dez.itens.find(i => i.descricao === 'Luz')!
    expect(luz).toMatchObject({ origem: 'conta', cartao: null, numero: null, numParcelas: null, valorCentavos: 8000 })
  })
})
