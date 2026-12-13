import { beforeEach, describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { parcela as parcelaTable, pessoa as pessoaTable } from '../server/db/schema'
import { criarCompra } from '../server/utils/compra'
import { faturaAberta } from '../server/utils/fatura'
import {
  atualizarDivisao,
  criarDivisao,
  dividirIgual,
  divisoesDaParcela,
  marcarRecebido,
  removerDivisao,
  resumoDivisaoParcela,
  totaisPorPessoa,
} from '../server/utils/divisao'
import { criarDbDeTeste, inserirCartao, inserirCategoria } from './helpers/db'

type Db = ReturnType<typeof criarDbDeTeste>

// Monta um lançamento (1 parcela de 293,53) e devolve o id da parcela.
function montarParcela(db: Db, valorCentavos = 29353): number {
  const cartao = inserirCartao(db)
  const cat = inserirCategoria(db, 'Outros')
  const fatura = faturaAberta(db, cartao.id, '2026-12-01')
  const compra = criarCompra(db, {
    descricao: 'Economart',
    categoriaId: cat.id,
    valorTotalCentavos: valorCentavos,
    numParcelas: 1,
    faturaId: fatura.id,
    dataCompra: null,
  })
  return db.select().from(parcelaTable).where(eq(parcelaTable.compraId, compra.id)).get()!.id
}

function inserirPessoa(db: Db, nome: string): number {
  return db.insert(pessoaTable).values({ nome }).returning().get().id
}

describe('divisão de despesas', () => {
  let db: Db
  let parcelaId: number

  beforeEach(() => {
    db = criarDbDeTeste()
    parcelaId = montarParcela(db)
  })

  it('cria divisão por nome (find-or-create) e calcula sua parte como resto', () => {
    criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 10000 })

    const resumo = resumoDivisaoParcela(db, parcelaId)
    expect(resumo.valorParcelaCentavos).toBe(29353)
    expect(resumo.divididoCentavos).toBe(10000)
    expect(resumo.aReceberCentavos).toBe(10000)
    expect(resumo.suaParteCentavos).toBe(19353)

    const itens = divisoesDaParcela(db, parcelaId)
    expect(itens).toHaveLength(1)
    expect(itens[0]!.pessoa).toBe('João')
    expect(itens[0]!.status).toBe('em aberto')
  })

  it('recusa soma que ultrapassa o valor da parcela', () => {
    criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 20000 })
    expect(() => criarDivisao(db, parcelaId, { nome: 'Maria', valorCentavos: 10000 }))
      .toThrow(/ultrapassa/)
  })

  it('recusa a mesma pessoa duas vezes na mesma linha', () => {
    criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 5000 })
    expect(() => criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 1000 }))
      .toThrow(/já está/)
  })

  it('atualiza o valor revalidando a soma', () => {
    const d = criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 5000 })
    atualizarDivisao(db, d.id, 29353)
    expect(resumoDivisaoParcela(db, parcelaId).suaParteCentavos).toBe(0)
    expect(() => atualizarDivisao(db, d.id, 29354)).toThrow(/ultrapassa/)
  })

  it('marca recebido e desfaz (muda o a receber, não o dividido)', () => {
    const d = criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 10000 })
    marcarRecebido(db, d.id, true)
    let resumo = resumoDivisaoParcela(db, parcelaId)
    expect(resumo.aReceberCentavos).toBe(0)
    expect(resumo.divididoCentavos).toBe(10000)
    expect(divisoesDaParcela(db, parcelaId)[0]!.status).toBe('recebido')

    marcarRecebido(db, d.id, false)
    resumo = resumoDivisaoParcela(db, parcelaId)
    expect(resumo.aReceberCentavos).toBe(10000)
  })

  it('remove uma divisão', () => {
    const d = criarDivisao(db, parcelaId, { nome: 'João', valorCentavos: 10000 })
    removerDivisao(db, d.id)
    expect(divisoesDaParcela(db, parcelaId)).toHaveLength(0)
  })

  it('divide igualmente sem a minha parte (eu não entro no rateio)', () => {
    const a = inserirPessoa(db, 'Ana')
    const b = inserirPessoa(db, 'Bia')
    dividirIgual(db, parcelaId, { pessoaIds: [a, b], incluirMinhaParte: false })

    const resumo = resumoDivisaoParcela(db, parcelaId)
    // ratear(29353, 2) = [14677, 14676] → tudo é a receber, sua parte = 0
    expect(resumo.aReceberCentavos).toBe(29353)
    expect(resumo.suaParteCentavos).toBe(0)
    const valores = divisoesDaParcela(db, parcelaId).map(d => d.valorCentavos)
    expect(valores).toEqual([14677, 14676])
  })

  it('divide igualmente incluindo a minha parte (sobra é minha)', () => {
    const a = inserirPessoa(db, 'Ana')
    const b = inserirPessoa(db, 'Bia')
    dividirIgual(db, parcelaId, { pessoaIds: [a, b], incluirMinhaParte: true })

    const resumo = resumoDivisaoParcela(db, parcelaId)
    // ratear(29353, 3) = [9785, 9784, 9784]; pessoas pegam [9784, 9784]; minha parte = 9785
    expect(resumo.suaParteCentavos).toBe(9785)
    expect(resumo.aReceberCentavos).toBe(19568)
    expect(divisoesDaParcela(db, parcelaId).map(d => d.valorCentavos)).toEqual([9784, 9784])
  })

  it('dividir igualmente substitui as divisões anteriores', () => {
    criarDivisao(db, parcelaId, { nome: 'Antigo', valorCentavos: 5000 })
    const a = inserirPessoa(db, 'Ana')
    dividirIgual(db, parcelaId, { pessoaIds: [a], incluirMinhaParte: false })
    const itens = divisoesDaParcela(db, parcelaId)
    expect(itens).toHaveLength(1)
    expect(itens[0]!.pessoa).toBe('Ana')
  })

  it('totais por pessoa somam só o que está em aberto', () => {
    const joao = inserirPessoa(db, 'João')
    const maria = inserirPessoa(db, 'Maria')
    criarDivisao(db, parcelaId, { pessoaId: joao, valorCentavos: 10000 })
    const dMaria = criarDivisao(db, parcelaId, { pessoaId: maria, valorCentavos: 5000 })
    marcarRecebido(db, dMaria.id, true)

    const totais = totaisPorPessoa(db)
    const porNome = Object.fromEntries(totais.map(t => [t.pessoa, t.aReceberCentavos]))
    expect(porNome['João']).toBe(10000)
    expect(porNome['Maria']).toBe(0) // recebido não conta
  })
})
