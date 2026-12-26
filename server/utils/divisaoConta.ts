// Divisão das contas da casa (docs/modelo-dados.md → "Divisão das contas").
//
// Espelha server/utils/divisao.ts (o "a receber" da fatura), mas ligado à `conta_mensal`.
// Duas regras próprias, porque a conta se repete todo mês:
//  - **Persistência**: ao materializar um mês novo, as partes são copiadas da ocorrência
//    anterior e reescaladas na mesma proporção para o novo valor (`copiarDivisaoParaNovoMes`).
//  - **Propagação**: mexer na divisão de um mês reescreve, na mesma proporção, os meses
//    seguintes que ainda não foram pagos nem tiveram parte recebida (`propagarAdiante`).
// Assim a divisão "fica salva de um mês para o outro" e acompanha o valor que varia.
import { and, asc, desc, eq, gt, isNotNull, isNull, lt, lte, ne, sql } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import type { ContaMensal, DivisaoConta, Pessoa } from '../db/schema'
import { hojeEmSaoPaulo, mesSeguinte } from './datas'
import { ratear, reescalarPartes } from './rateio'

type Db = BetterSQLite3Database<typeof schema>

type StatusDivisaoConta = 'em aberto' | 'recebido'

export interface DivisaoDaConta {
  id: number
  pessoaId: number
  pessoa: string
  valorCentavos: number
  recebidoEm: string | null
  status: StatusDivisaoConta
}

export interface ResumoDivisaoConta {
  valorCentavos: number
  divididoCentavos: number // soma de todas as divisões
  aReceberCentavos: number // soma das divisões em aberto
  suaParteCentavos: number // valor da conta − dividido
}

function carregarContaMensal(db: Db, contaMensalId: number): ContaMensal {
  const c = db.select().from(schema.contaMensal).where(eq(schema.contaMensal.id, contaMensalId)).get()
  if (!c) throw new Error(`Conta do mês ${contaMensalId} não encontrada`)
  return c
}

/** Soma das divisões de uma ocorrência, opcionalmente ignorando uma (ao editar). */
function somaDivisoes(db: Db, contaMensalId: number, exceto?: number): number {
  const cond = exceto
    ? and(eq(schema.divisaoConta.contaMensalId, contaMensalId), ne(schema.divisaoConta.id, exceto))
    : eq(schema.divisaoConta.contaMensalId, contaMensalId)
  const linha = db
    .select({ total: sql<number>`coalesce(sum(${schema.divisaoConta.valorCentavos}), 0)` })
    .from(schema.divisaoConta)
    .where(cond)
    .get()
  return linha?.total ?? 0
}

/** Pessoa existente por id, ou cria/obtém por nome (find-or-create idempotente). */
function resolverPessoa(db: Db, pessoaId?: number, nome?: string): Pessoa {
  if (pessoaId) {
    const p = db.select().from(schema.pessoa).where(eq(schema.pessoa.id, pessoaId)).get()
    if (!p) throw new Error(`Pessoa ${pessoaId} não encontrada`)
    return p
  }
  const limpo = (nome ?? '').trim()
  if (!limpo) throw new Error('Informe a pessoa')
  const existente = db.select().from(schema.pessoa).where(eq(schema.pessoa.nome, limpo)).get()
  if (existente) return existente
  return db.insert(schema.pessoa).values({ nome: limpo }).returning().get()
}

/** Partes (pessoa + valor) de uma ocorrência, em ordem estável. */
function partesDaContaMensal(db: Db, contaMensalId: number): { pessoaId: number, valorCentavos: number }[] {
  return db
    .select({ pessoaId: schema.divisaoConta.pessoaId, valorCentavos: schema.divisaoConta.valorCentavos })
    .from(schema.divisaoConta)
    .where(eq(schema.divisaoConta.contaMensalId, contaMensalId))
    .orderBy(asc(schema.divisaoConta.id))
    .all()
}

/** Há alguma parte já recebida nesta ocorrência? (não mexer no que já foi acertado) */
function temParteRecebida(db: Db, contaMensalId: number): boolean {
  return !!db
    .select({ id: schema.divisaoConta.id })
    .from(schema.divisaoConta)
    .where(and(eq(schema.divisaoConta.contaMensalId, contaMensalId), isNotNull(schema.divisaoConta.recebidoEm)))
    .get()
}

/**
 * Reescreve a divisão dos meses seguintes da mesma conta, na mesma proporção do mês
 * de origem, para o valor de cada mês. Pula meses já pagos ou com parte recebida.
 */
function propagarAdiante(db: Db, contaMensalId: number): void {
  const origem = carregarContaMensal(db, contaMensalId)
  const partes = partesDaContaMensal(db, contaMensalId)

  const posteriores = db
    .select()
    .from(schema.contaMensal)
    .where(and(
      eq(schema.contaMensal.contaFixaId, origem.contaFixaId),
      gt(schema.contaMensal.mesReferencia, origem.mesReferencia),
    ))
    .all()

  for (const alvo of posteriores) {
    if (alvo.pagaEm || temParteRecebida(db, alvo.id)) continue
    db.delete(schema.divisaoConta).where(eq(schema.divisaoConta.contaMensalId, alvo.id)).run()
    if (!partes.length) continue
    const escalados = reescalarPartes(partes.map(p => p.valorCentavos), origem.valorCentavos, alvo.valorCentavos)
    db.insert(schema.divisaoConta)
      .values(partes.map((p, i) => ({ contaMensalId: alvo.id, pessoaId: p.pessoaId, valorCentavos: escalados[i]! })))
      .run()
  }
}

/**
 * Carry-forward: copia a divisão da ocorrência anterior (mês mais recente < o novo) para
 * uma `conta_mensal` recém-criada, reescalando na proporção para o valor do novo mês.
 * Chamado por `contasDoMes` ao materializar um mês. Sem origem, não faz nada.
 */
export function copiarDivisaoParaNovoMes(db: Db, nova: ContaMensal): void {
  const origem = db
    .select()
    .from(schema.contaMensal)
    .where(and(
      eq(schema.contaMensal.contaFixaId, nova.contaFixaId),
      lt(schema.contaMensal.mesReferencia, nova.mesReferencia),
    ))
    .orderBy(desc(schema.contaMensal.mesReferencia))
    .limit(1)
    .get()
  if (!origem) return

  const partes = partesDaContaMensal(db, origem.id)
  if (!partes.length) return
  const escalados = reescalarPartes(partes.map(p => p.valorCentavos), origem.valorCentavos, nova.valorCentavos)
  db.insert(schema.divisaoConta)
    .values(partes.map((p, i) => ({ contaMensalId: nova.id, pessoaId: p.pessoaId, valorCentavos: escalados[i]! })))
    .run()
}

/**
 * Reescala as partes de uma ocorrência quando o valor do mês muda, mantendo a proporção.
 * Só mexe nas partes **em aberto**: as já recebidas ficam congeladas (é dinheiro que já
 * entrou). Recusa se o novo valor não cobrir o que já foi recebido + o aberto reescalado.
 */
export function reescalarDivisaoAoMudarValor(db: Db, contaMensalId: number, valorAntigo: number, valorNovo: number): void {
  const linhas = db
    .select({ id: schema.divisaoConta.id, valorCentavos: schema.divisaoConta.valorCentavos, recebidoEm: schema.divisaoConta.recebidoEm })
    .from(schema.divisaoConta)
    .where(eq(schema.divisaoConta.contaMensalId, contaMensalId))
    .orderBy(asc(schema.divisaoConta.id))
    .all()

  const abertas = linhas.filter(l => !l.recebidoEm)
  const somaRecebidas = linhas.filter(l => l.recebidoEm).reduce((a, l) => a + l.valorCentavos, 0)
  const escalados = abertas.length ? reescalarPartes(abertas.map(l => l.valorCentavos), valorAntigo, valorNovo) : []

  if (somaRecebidas + escalados.reduce((a, b) => a + b, 0) > valorNovo) {
    throw new Error('O novo valor não cobre as partes já recebidas; ajuste a divisão primeiro')
  }

  for (let i = 0; i < abertas.length; i++) {
    db.update(schema.divisaoConta)
      .set({ valorCentavos: escalados[i]! })
      .where(eq(schema.divisaoConta.id, abertas[i]!.id))
      .run()
  }
}

/** Divisões de uma ocorrência, com nome da pessoa e status derivado. */
export function divisoesDaConta(db: Db, contaMensalId: number): DivisaoDaConta[] {
  const linhas = db
    .select({
      id: schema.divisaoConta.id,
      pessoaId: schema.divisaoConta.pessoaId,
      pessoa: schema.pessoa.nome,
      valorCentavos: schema.divisaoConta.valorCentavos,
      recebidoEm: schema.divisaoConta.recebidoEm,
    })
    .from(schema.divisaoConta)
    .innerJoin(schema.pessoa, eq(schema.pessoa.id, schema.divisaoConta.pessoaId))
    .where(eq(schema.divisaoConta.contaMensalId, contaMensalId))
    .orderBy(asc(schema.divisaoConta.id))
    .all()
  return linhas.map(l => ({ ...l, status: l.recebidoEm ? 'recebido' : 'em aberto' }))
}

/** Resumo de uma ocorrência: valor, dividido, a receber e a sua parte (resto). */
export function resumoDivisaoConta(db: Db, contaMensalId: number): ResumoDivisaoConta {
  const conta = carregarContaMensal(db, contaMensalId)
  const dividido = somaDivisoes(db, contaMensalId)
  const aReceber = db
    .select({ total: sql<number>`coalesce(sum(${schema.divisaoConta.valorCentavos}), 0)` })
    .from(schema.divisaoConta)
    .where(and(eq(schema.divisaoConta.contaMensalId, contaMensalId), isNull(schema.divisaoConta.recebidoEm)))
    .get()
  return {
    valorCentavos: conta.valorCentavos,
    divididoCentavos: dividido,
    aReceberCentavos: aReceber?.total ?? 0,
    suaParteCentavos: conta.valorCentavos - dividido,
  }
}

/** Cria uma divisão; valida que a soma não ultrapassa o valor da conta. Propaga adiante. */
export function criarDivisaoConta(
  db: Db,
  contaMensalId: number,
  dados: { pessoaId?: number, nome?: string, valorCentavos: number },
): DivisaoConta {
  return db.transaction((tx) => {
    const conta = carregarContaMensal(tx, contaMensalId)
    const pessoa = resolverPessoa(tx, dados.pessoaId, dados.nome)

    const jaExiste = tx
      .select()
      .from(schema.divisaoConta)
      .where(and(eq(schema.divisaoConta.contaMensalId, contaMensalId), eq(schema.divisaoConta.pessoaId, pessoa.id)))
      .get()
    if (jaExiste) {
      throw new Error('Essa pessoa já está nesta divisão — edite o valor existente')
    }

    if (somaDivisoes(tx, contaMensalId) + dados.valorCentavos > conta.valorCentavos) {
      throw new Error('A soma das divisões ultrapassa o valor da conta')
    }

    const criada = tx
      .insert(schema.divisaoConta)
      .values({ contaMensalId, pessoaId: pessoa.id, valorCentavos: dados.valorCentavos })
      .returning()
      .get()
    propagarAdiante(tx, contaMensalId)
    return criada
  })
}

/** Atualiza o valor de uma divisão; revalida a soma. Propaga adiante. */
export function atualizarDivisaoConta(db: Db, id: number, valorCentavos: number): DivisaoConta {
  return db.transaction((tx) => {
    const atual = tx.select().from(schema.divisaoConta).where(eq(schema.divisaoConta.id, id)).get()
    if (!atual) throw new Error(`Divisão ${id} não encontrada`)

    const conta = carregarContaMensal(tx, atual.contaMensalId)
    if (somaDivisoes(tx, atual.contaMensalId, id) + valorCentavos > conta.valorCentavos) {
      throw new Error('A soma das divisões ultrapassa o valor da conta')
    }

    const atualizada = tx
      .update(schema.divisaoConta)
      .set({ valorCentavos })
      .where(eq(schema.divisaoConta.id, id))
      .returning()
      .get()
    propagarAdiante(tx, atual.contaMensalId)
    return atualizada
  })
}

/** Remove uma divisão. Propaga adiante (a pessoa sai também dos meses seguintes). */
export function removerDivisaoConta(db: Db, id: number): void {
  db.transaction((tx) => {
    const atual = tx.select().from(schema.divisaoConta).where(eq(schema.divisaoConta.id, id)).get()
    if (!atual) throw new Error(`Divisão ${id} não encontrada`)
    tx.delete(schema.divisaoConta).where(eq(schema.divisaoConta.id, id)).run()
    propagarAdiante(tx, atual.contaMensalId)
  })
}

/** Marca uma divisão como recebida (hoje em SP) ou desfaz (null). Não propaga: é do mês. */
export function marcarRecebidoConta(db: Db, id: number, recebido: boolean): DivisaoConta {
  const atualizada = db
    .update(schema.divisaoConta)
    .set({ recebidoEm: recebido ? hojeEmSaoPaulo() : null })
    .where(eq(schema.divisaoConta.id, id))
    .returning()
    .get()
  if (!atualizada) throw new Error(`Divisão ${id} não encontrada`)
  return atualizada
}

/**
 * Divide a conta do mês em partes iguais entre as pessoas (substitui a divisão atual).
 * Com `incluirMinhaParte`, rateia por (pessoas + 1) e a sua parte fica como resto.
 * Propaga adiante.
 */
export function dividirIgualConta(
  db: Db,
  contaMensalId: number,
  opcoes: { pessoaIds: number[], incluirMinhaParte: boolean },
): DivisaoDaConta[] {
  const { pessoaIds, incluirMinhaParte } = opcoes
  if (pessoaIds.length === 0) throw new Error('Informe ao menos uma pessoa')

  return db.transaction((tx) => {
    const conta = carregarContaMensal(tx, contaMensalId)
    for (const pid of pessoaIds) {
      if (!tx.select().from(schema.pessoa).where(eq(schema.pessoa.id, pid)).get()) {
        throw new Error(`Pessoa ${pid} não encontrada`)
      }
    }

    const partes = incluirMinhaParte ? pessoaIds.length + 1 : pessoaIds.length
    const valores = ratear(conta.valorCentavos, partes)
    const valoresPessoas = incluirMinhaParte ? valores.slice(1) : valores

    tx.delete(schema.divisaoConta).where(eq(schema.divisaoConta.contaMensalId, contaMensalId)).run()
    tx.insert(schema.divisaoConta)
      .values(pessoaIds.map((pessoaId, i) => ({ contaMensalId, pessoaId, valorCentavos: valoresPessoas[i]! })))
      .run()

    propagarAdiante(tx, contaMensalId)
    return divisoesDaConta(tx, contaMensalId)
  })
}

export interface TotalPorPessoaConta {
  pessoaId: number
  pessoa: string
  aReceberCentavos: number
}

/**
 * A receber de contas por pessoa (divisões em aberto), de ocorrências até o **mês
 * seguinte** ao atual (a conta do próximo mês já é uma cobrança que a pessoa planeja;
 * escolha da Esther). Meses além desse (+2 em diante, pré-materializados) não contam.
 * Left join preserva pessoas sem nenhuma divisão (total 0).
 */
export function totaisPorPessoaContas(db: Db, mesAtual: string): TotalPorPessoaConta[] {
  const limite = mesSeguinte(mesAtual)
  return db
    .select({
      pessoaId: schema.pessoa.id,
      pessoa: schema.pessoa.nome,
      aReceberCentavos: sql<number>`coalesce(sum(case when ${schema.divisaoConta.recebidoEm} is null and ${schema.contaMensal.mesReferencia} <= ${limite} then ${schema.divisaoConta.valorCentavos} else 0 end), 0)`,
    })
    .from(schema.pessoa)
    .leftJoin(schema.divisaoConta, eq(schema.divisaoConta.pessoaId, schema.pessoa.id))
    .leftJoin(schema.contaMensal, eq(schema.contaMensal.id, schema.divisaoConta.contaMensalId))
    .groupBy(schema.pessoa.id)
    .all()
}

export interface LancamentoContaDaPessoa {
  origem: 'conta'
  descricao: string // descrição da conta fixa (aluguel, luz…)
  mesReferencia: string // YYYY-MM da ocorrência
  valorCentavos: number
}

/**
 * Contas da casa em aberto de uma pessoa. Mesmos filtros de `totaisPorPessoaContas`
 * (em aberto + ocorrência até o **mês seguinte** ao atual; sem filtrar `conta_fixa`
 * arquivada, igual ao total), para que a soma destes itens bata com o total daquela.
 */
export function lancamentosContaDaPessoa(db: Db, pessoaId: number, mesAtual: string): LancamentoContaDaPessoa[] {
  return db
    .select({
      descricao: schema.contaFixa.descricao,
      mesReferencia: schema.contaMensal.mesReferencia,
      valorCentavos: schema.divisaoConta.valorCentavos,
    })
    .from(schema.divisaoConta)
    .innerJoin(schema.contaMensal, eq(schema.contaMensal.id, schema.divisaoConta.contaMensalId))
    .innerJoin(schema.contaFixa, eq(schema.contaFixa.id, schema.contaMensal.contaFixaId))
    .where(and(
      eq(schema.divisaoConta.pessoaId, pessoaId),
      isNull(schema.divisaoConta.recebidoEm),
      lte(schema.contaMensal.mesReferencia, mesSeguinte(mesAtual)),
    ))
    .all()
    .map(r => ({ origem: 'conta' as const, ...r }))
}
