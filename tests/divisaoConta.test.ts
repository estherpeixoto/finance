import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { contaMensal, pessoa } from '../server/db/schema'
import { contasDoMes } from '../server/utils/contaFixa'
import {
  atualizarDivisaoConta,
  criarDivisaoConta,
  divisoesDaConta,
  dividirIgualConta,
  marcarRecebidoConta,
  reescalarDivisaoAoMudarValor,
  resumoDivisaoConta,
  totaisPorPessoaContas,
} from '../server/utils/divisaoConta'
import { criarDbDeTeste, inserirContaFixa, type DbDeTeste } from './helpers/db'

function inserirPessoa(db: DbDeTeste, nome: string) {
  return db.insert(pessoa).values({ nome }).returning().get()
}

describe('divisão de contas — básico', () => {
  it('cria divisão e resume valor/dividido/a receber/sua parte', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')

    criarDivisaoConta(db, luz!.id, { pessoaId: fulano.id, valorCentavos: 8000 })
    expect(resumoDivisaoConta(db, luz!.id)).toMatchObject({
      valorCentavos: 20000,
      divididoCentavos: 8000,
      aReceberCentavos: 8000,
      suaParteCentavos: 12000,
    })
  })

  it('recusa soma das divisões maior que o valor da conta', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')

    criarDivisaoConta(db, luz!.id, { pessoaId: fulano.id, valorCentavos: 8000 })
    expect(() => criarDivisaoConta(db, luz!.id, { nome: 'Beltrano', valorCentavos: 13000 })).toThrow()
  })

  it('divide igualmente incluindo a minha parte (sobra fica comigo)', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')

    const itens = dividirIgualConta(db, luz!.id, { pessoaIds: [fulano.id], incluirMinhaParte: true })
    expect(itens).toHaveLength(1)
    expect(itens[0]!.valorCentavos).toBe(10000)
    expect(resumoDivisaoConta(db, luz!.id).suaParteCentavos).toBe(10000)
  })

  it('reescala as partes na proporção quando o valor do mês muda', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 20000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')
    criarDivisaoConta(db, luz!.id, { pessoaId: fulano.id, valorCentavos: 10000 }) // 50%

    reescalarDivisaoAoMudarValor(db, luz!.id, 20000, 30000)
    expect(divisoesDaConta(db, luz!.id)[0]!.valorCentavos).toBe(15000) // 50% de 30000
  })
})

describe('divisão de contas — persistência mês a mês', () => {
  it('carry-forward: mês novo herda a divisão reescalada na proporção', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 21000, diaVencimento: 20 })
    const fulano = inserirPessoa(db, 'Fulano')

    const [dez] = contasDoMes(db, '2026-12', '2026-12-01')
    // Dezembro veio R$200 (editado); meio a meio = 10000 pra Fulano (50%).
    db.update(contaMensal).set({ valorCentavos: 20000 }).where(eq(contaMensal.id, dez!.id)).run()
    criarDivisaoConta(db, dez!.id, { pessoaId: fulano.id, valorCentavos: 10000 })

    // Janeiro materializa no valor-padrão (21000) e herda 50% → 10500.
    const [jan] = contasDoMes(db, '2027-01', '2026-12-01')
    expect(divisoesDaConta(db, jan!.id).map(d => d.valorCentavos)).toEqual([10500])
    expect(jan!.aReceberCentavos).toBe(10500)
    expect(jan!.suaParteCentavos).toBe(10500)
  })

  it('propaga para o mês seguinte não pago; não mexe em mês pago', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Net', valorPadraoCentavos: 10000, diaVencimento: 10 })
    const fulano = inserirPessoa(db, 'Fulano')

    const [dez] = contasDoMes(db, '2026-12', '2026-12-01')
    const [jan] = contasDoMes(db, '2027-01', '2026-12-01') // existe, sem divisão

    dividirIgualConta(db, dez!.id, { pessoaIds: [fulano.id], incluirMinhaParte: true }) // Fulano 5000
    expect(divisoesDaConta(db, jan!.id).map(d => d.valorCentavos)).toEqual([5000]) // propagou

    // Janeiro pago: alterar dezembro não reescreve mais janeiro.
    db.update(contaMensal).set({ pagaEm: '2027-01-05' }).where(eq(contaMensal.id, jan!.id)).run()
    const dezFulano = divisoesDaConta(db, dez!.id)[0]!
    atualizarDivisaoConta(db, dezFulano.id, 3000)
    expect(divisoesDaConta(db, jan!.id).map(d => d.valorCentavos)).toEqual([5000]) // intacto
  })

  it('não reescreve mês que já teve parte recebida', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Net', valorPadraoCentavos: 10000, diaVencimento: 10 })
    const fulano = inserirPessoa(db, 'Fulano')

    const [dez] = contasDoMes(db, '2026-12', '2026-12-01')
    const [jan] = contasDoMes(db, '2027-01', '2026-12-01')
    dividirIgualConta(db, dez!.id, { pessoaIds: [fulano.id], incluirMinhaParte: true })

    // Fulano já pagou janeiro: não mexer mais nessa ocorrência.
    marcarRecebidoConta(db, divisoesDaConta(db, jan!.id)[0]!.id, true)
    const dezFulano = divisoesDaConta(db, dez!.id)[0]!
    atualizarDivisaoConta(db, dezFulano.id, 2000)
    expect(divisoesDaConta(db, jan!.id)[0]!.valorCentavos).toBe(5000) // intacto
  })

  it('ao mudar o valor, congela as partes já recebidas (não perde o que entrou)', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 21000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')
    criarDivisaoConta(db, luz!.id, { pessoaId: fulano.id, valorCentavos: 10500 })
    marcarRecebidoConta(db, divisoesDaConta(db, luz!.id)[0]!.id, true) // Fulano pagou

    reescalarDivisaoAoMudarValor(db, luz!.id, 21000, 30000) // a conta subiu
    const d = divisoesDaConta(db, luz!.id)[0]!
    expect(d.valorCentavos).toBe(10500) // congelado, não virou 15000
    expect(d.status).toBe('recebido')
  })

  it('recusa novo valor que não cobre as partes já recebidas', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Luz', valorPadraoCentavos: 21000, diaVencimento: 20 })
    const [luz] = contasDoMes(db, '2026-12', '2026-12-01')
    const fulano = inserirPessoa(db, 'Fulano')
    criarDivisaoConta(db, luz!.id, { pessoaId: fulano.id, valorCentavos: 10500 })
    marcarRecebidoConta(db, divisoesDaConta(db, luz!.id)[0]!.id, true)

    expect(() => reescalarDivisaoAoMudarValor(db, luz!.id, 21000, 5000)).toThrow()
  })

  it('a receber por pessoa inclui o mês seguinte, mas ignora de +2 em diante', () => {
    const db = criarDbDeTeste()
    inserirContaFixa(db, { descricao: 'Net', valorPadraoCentavos: 10000, diaVencimento: 10 })
    const fulano = inserirPessoa(db, 'Fulano')

    const [dez] = contasDoMes(db, '2026-12', '2026-12-15')
    dividirIgualConta(db, dez!.id, { pessoaIds: [fulano.id], incluirMinhaParte: true }) // 5000
    contasDoMes(db, '2027-01', '2026-12-15') // janeiro (mês seguinte) herda 5000 → conta
    contasDoMes(db, '2027-02', '2026-12-15') // fevereiro (+2) herda 5000 → não conta

    const t = totaisPorPessoaContas(db, '2026-12')
    expect(t.find(x => x.pessoaId === fulano.id)!.aReceberCentavos).toBe(10000) // dez + jan
  })
})
