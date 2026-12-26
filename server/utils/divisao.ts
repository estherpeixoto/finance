// Divisão de despesas (docs/modelo-dados.md → "Divisão de despesas").
//
// Uma divisão é o que uma pessoa deve numa linha da fatura (parcela). É um
// "a receber": não altera o total da fatura nem o limite do cartão. A sua parte
// é o resto (valor da parcela − soma das divisões). Recebe `db` por parâmetro
// (injeção) para ser testável contra um SQLite isolado.
import { and, eq, isNull, ne, sql } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import type { Divisao, Pessoa } from '../db/schema'
import { hojeEmSaoPaulo } from './datas'
import { ratear } from './rateio'

type Db = BetterSQLite3Database<typeof schema>

export type StatusDivisao = 'em aberto' | 'recebido'

export interface DivisaoDaParcela {
  id: number
  pessoaId: number
  pessoa: string
  valorCentavos: number
  recebidoEm: string | null
  status: StatusDivisao
}

export interface ResumoDivisao {
  valorParcelaCentavos: number
  divididoCentavos: number // soma de todas as divisões
  aReceberCentavos: number // soma das divisões em aberto
  suaParteCentavos: number // valor da parcela − dividido
}

function carregarParcela(db: Db, parcelaId: number) {
  const p = db.select().from(schema.parcela).where(eq(schema.parcela.id, parcelaId)).get()
  if (!p) throw new Error(`Parcela ${parcelaId} não encontrada`)
  return p
}

/** Soma das divisões de uma parcela, opcionalmente ignorando uma divisão (ao editar). */
function somaDivisoes(db: Db, parcelaId: number, exceto?: number): number {
  const cond = exceto
    ? and(eq(schema.divisao.parcelaId, parcelaId), ne(schema.divisao.id, exceto))
    : eq(schema.divisao.parcelaId, parcelaId)
  const linha = db
    .select({ total: sql<number>`coalesce(sum(${schema.divisao.valorCentavos}), 0)` })
    .from(schema.divisao)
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

/** Divisões de uma parcela, com o nome da pessoa e o status derivado. */
export function divisoesDaParcela(db: Db, parcelaId: number): DivisaoDaParcela[] {
  const linhas = db
    .select({
      id: schema.divisao.id,
      pessoaId: schema.divisao.pessoaId,
      pessoa: schema.pessoa.nome,
      valorCentavos: schema.divisao.valorCentavos,
      recebidoEm: schema.divisao.recebidoEm,
    })
    .from(schema.divisao)
    .innerJoin(schema.pessoa, eq(schema.pessoa.id, schema.divisao.pessoaId))
    .where(eq(schema.divisao.parcelaId, parcelaId))
    .orderBy(schema.divisao.id)
    .all()
  return linhas.map(l => ({
    ...l,
    status: l.recebidoEm ? 'recebido' : 'em aberto',
  }))
}

/** Resumo de uma parcela: valor, dividido, a receber e a sua parte (resto). */
export function resumoDivisaoParcela(db: Db, parcelaId: number): ResumoDivisao {
  const parcela = carregarParcela(db, parcelaId)
  const dividido = somaDivisoes(db, parcelaId)
  const aReceber = db
    .select({ total: sql<number>`coalesce(sum(${schema.divisao.valorCentavos}), 0)` })
    .from(schema.divisao)
    .where(and(eq(schema.divisao.parcelaId, parcelaId), isNull(schema.divisao.recebidoEm)))
    .get()
  return {
    valorParcelaCentavos: parcela.valorCentavos,
    divididoCentavos: dividido,
    aReceberCentavos: aReceber?.total ?? 0,
    suaParteCentavos: parcela.valorCentavos - dividido,
  }
}

/** Cria uma divisão; valida que a soma não ultrapassa o valor da parcela. */
export function criarDivisao(
  db: Db,
  parcelaId: number,
  dados: { pessoaId?: number, nome?: string, valorCentavos: number },
): Divisao {
  return db.transaction((tx) => {
    const parcela = carregarParcela(tx, parcelaId)
    const pessoa = resolverPessoa(tx, dados.pessoaId, dados.nome)

    const jaExiste = tx
      .select()
      .from(schema.divisao)
      .where(and(eq(schema.divisao.parcelaId, parcelaId), eq(schema.divisao.pessoaId, pessoa.id)))
      .get()
    if (jaExiste) {
      throw new Error('Essa pessoa já está nesta divisão — edite o valor existente')
    }

    const novoTotal = somaDivisoes(tx, parcelaId) + dados.valorCentavos
    if (novoTotal > parcela.valorCentavos) {
      throw new Error('A soma das divisões ultrapassa o valor da parcela')
    }

    return tx
      .insert(schema.divisao)
      .values({ parcelaId, pessoaId: pessoa.id, valorCentavos: dados.valorCentavos })
      .returning()
      .get()
  })
}

/** Atualiza o valor de uma divisão; revalida a soma. */
export function atualizarDivisao(db: Db, id: number, valorCentavos: number): Divisao {
  return db.transaction((tx) => {
    const atual = tx.select().from(schema.divisao).where(eq(schema.divisao.id, id)).get()
    if (!atual) throw new Error(`Divisão ${id} não encontrada`)

    const parcela = carregarParcela(tx, atual.parcelaId)
    const novoTotal = somaDivisoes(tx, atual.parcelaId, id) + valorCentavos
    if (novoTotal > parcela.valorCentavos) {
      throw new Error('A soma das divisões ultrapassa o valor da parcela')
    }

    return tx
      .update(schema.divisao)
      .set({ valorCentavos })
      .where(eq(schema.divisao.id, id))
      .returning()
      .get()
  })
}

/** Remove uma divisão. */
export function removerDivisao(db: Db, id: number): void {
  const r = db.delete(schema.divisao).where(eq(schema.divisao.id, id)).run()
  if (r.changes === 0) throw new Error(`Divisão ${id} não encontrada`)
}

/** Marca uma divisão como recebida (hoje em SP) ou desfaz (null). */
export function marcarRecebido(db: Db, id: number, recebido: boolean): Divisao {
  const atualizada = db
    .update(schema.divisao)
    .set({ recebidoEm: recebido ? hojeEmSaoPaulo() : null })
    .where(eq(schema.divisao.id, id))
    .returning()
    .get()
  if (!atualizada) throw new Error(`Divisão ${id} não encontrada`)
  return atualizada
}

/**
 * Divide a parcela em partes iguais entre as pessoas informadas.
 * Com `incluirMinhaParte`, rateia por (pessoas + 1) e cria divisões só para as
 * pessoas — a sua parte fica como resto. Substitui as divisões atuais da parcela.
 */
export function dividirIgual(
  db: Db,
  parcelaId: number,
  opcoes: { pessoaIds: number[], incluirMinhaParte: boolean },
): DivisaoDaParcela[] {
  const { pessoaIds, incluirMinhaParte } = opcoes
  if (pessoaIds.length === 0) throw new Error('Informe ao menos uma pessoa')

  return db.transaction((tx) => {
    const parcela = carregarParcela(tx, parcelaId)
    // Confere que todas as pessoas existem.
    for (const pid of pessoaIds) {
      const p = tx.select().from(schema.pessoa).where(eq(schema.pessoa.id, pid)).get()
      if (!p) throw new Error(`Pessoa ${pid} não encontrada`)
    }

    const partes = incluirMinhaParte ? pessoaIds.length + 1 : pessoaIds.length
    const valores = ratear(parcela.valorCentavos, partes)
    // Se a sua parte entra, ela é a 1ª fatia (que leva o resto); as pessoas pegam o resto.
    const valoresPessoas = incluirMinhaParte ? valores.slice(1) : valores

    tx.delete(schema.divisao).where(eq(schema.divisao.parcelaId, parcelaId)).run()
    tx.insert(schema.divisao)
      .values(pessoaIds.map((pessoaId, i) => ({
        parcelaId,
        pessoaId,
        valorCentavos: valoresPessoas[i]!,
      })))
      .run()

    return divisoesDaParcela(tx, parcelaId)
  })
}

export interface TotalPorPessoa {
  pessoaId: number
  pessoa: string
  aReceberCentavos: number
}

/**
 * Pessoas com o total que devem (divisões em aberto), maior primeiro.
 * Divisões de compras arquivadas não contam — a dívida foi removida da fatura.
 * O left join até a compra preserva pessoas sem nenhuma divisão (total 0).
 */
export function totaisPorPessoa(db: Db): TotalPorPessoa[] {
  return db
    .select({
      pessoaId: schema.pessoa.id,
      pessoa: schema.pessoa.nome,
      aReceberCentavos: sql<number>`coalesce(sum(case when ${schema.divisao.recebidoEm} is null and ${schema.compra.arquivadaEm} is null then ${schema.divisao.valorCentavos} else 0 end), 0)`,
    })
    .from(schema.pessoa)
    .leftJoin(schema.divisao, eq(schema.divisao.pessoaId, schema.pessoa.id))
    .leftJoin(schema.parcela, eq(schema.parcela.id, schema.divisao.parcelaId))
    .leftJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .groupBy(schema.pessoa.id)
    .orderBy(sql`3 desc`, schema.pessoa.nome)
    .all()
}

export interface LancamentoCartaoDaPessoa {
  origem: 'cartao'
  descricao: string // nome fantasia da compra
  cartao: string
  mesReferencia: string // YYYY-MM da fatura
  numero: number
  numParcelas: number
  valorCentavos: number
}

/**
 * Lançamentos de cartão em aberto de uma pessoa (o que ela deve nas faturas).
 * Mesmos filtros de `totaisPorPessoa` (em aberto + compra não arquivada, todos os
 * meses), para que a soma destes itens bata com o total daquela.
 */
export function lancamentosDaPessoa(db: Db, pessoaId: number): LancamentoCartaoDaPessoa[] {
  return db
    .select({
      descricao: schema.compra.descricao,
      cartao: schema.cartao.nome,
      mesReferencia: schema.fatura.mesReferencia,
      numero: schema.parcela.numero,
      numParcelas: schema.compra.numParcelas,
      valorCentavos: schema.divisao.valorCentavos,
    })
    .from(schema.divisao)
    .innerJoin(schema.parcela, eq(schema.parcela.id, schema.divisao.parcelaId))
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .innerJoin(schema.fatura, eq(schema.fatura.id, schema.parcela.faturaId))
    .innerJoin(schema.cartao, eq(schema.cartao.id, schema.fatura.cartaoId))
    .where(and(
      eq(schema.divisao.pessoaId, pessoaId),
      isNull(schema.divisao.recebidoEm),
      isNull(schema.compra.arquivadaEm),
    ))
    .all()
    .map(r => ({ origem: 'cartao' as const, ...r }))
}
