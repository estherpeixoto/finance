// Regras de fatura (docs/modelo-dados.md).
//
// `statusFatura` é pura. `faturaAberta` e `proximaFatura` leem/criam no banco e
// recebem o `db` por parâmetro (injeção) para serem testáveis contra um SQLite
// isolado — o chamador real passa `useDb()`.
import { and, asc, desc, eq, gte, isNull, sql } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import type { Cartao, Fatura } from '../db/schema'
import { proximaOcorrenciaDoDia, ultimoDiaDoMes } from './datas'

type Db = BetterSQLite3Database<typeof schema>

export type StatusFatura = 'aberta' | 'fechada' | 'paga'

/** Status derivado (nunca gravado). */
export function statusFatura(
  fatura: Pick<Fatura, 'pagaEm' | 'dataFechamento'>,
  hoje: string,
): StatusFatura {
  if (fatura.pagaEm) return 'paga'
  // Comparação lexicográfica de YYYY-MM-DD = cronológica.
  if (fatura.dataFechamento >= hoje) return 'aberta'
  return 'fechada'
}

/** Datas de uma fatura calculadas a partir do cartão e de uma referência. */
function datasDaFatura(cartao: Pick<Cartao, 'diaFechamento' | 'diaVencimento'>, baseFechamento: string, inclusiveFechamento: boolean) {
  const dataFechamento = proximaOcorrenciaDoDia(cartao.diaFechamento, baseFechamento, {
    inclusive: inclusiveFechamento,
  })
  const dataVencimento = proximaOcorrenciaDoDia(cartao.diaVencimento, dataFechamento, {
    inclusive: false,
  })
  return { dataFechamento, dataVencimento, mesReferencia: dataVencimento.slice(0, 7) }
}

/** Insere a fatura; se já existir (índice único cartão+mês), devolve a existente. */
function criarOuObterFatura(
  db: Db,
  valores: typeof schema.fatura.$inferInsert,
): Fatura {
  const inserida = db
    .insert(schema.fatura)
    .values(valores)
    .onConflictDoNothing()
    .returning()
    .get()
  if (inserida) return inserida

  return db
    .select()
    .from(schema.fatura)
    .where(
      and(
        eq(schema.fatura.cartaoId, valores.cartaoId),
        eq(schema.fatura.mesReferencia, valores.mesReferencia),
      ),
    )
    .get()!
}

/**
 * Fatura aberta do cartão: a de menor `data_fechamento >= hoje`.
 * Se não existir, cria a partir das datas do cartão.
 */
export function faturaAberta(db: Db, cartaoId: number, hoje: string): Fatura {
  const existente = db
    .select()
    .from(schema.fatura)
    .where(and(eq(schema.fatura.cartaoId, cartaoId), gte(schema.fatura.dataFechamento, hoje)))
    .orderBy(asc(schema.fatura.dataFechamento))
    .limit(1)
    .get()
  if (existente) return existente

  const cartao = db
    .select()
    .from(schema.cartao)
    .where(eq(schema.cartao.id, cartaoId))
    .get()
  if (!cartao) throw new Error(`Cartão ${cartaoId} não encontrado`)

  const { dataFechamento, dataVencimento, mesReferencia } = datasDaFatura(cartao, hoje, true)
  return criarOuObterFatura(db, { cartaoId, mesReferencia, dataFechamento, dataVencimento })
}

/**
 * A fatura do mesmo cartão com o `mes_referencia` seguinte; cria se não existir.
 * As datas vêm da próxima ocorrência dos dias do cartão **depois** das datas atuais.
 */
export function proximaFatura(db: Db, fatura: Fatura): Fatura {
  const cartao = db
    .select()
    .from(schema.cartao)
    .where(eq(schema.cartao.id, fatura.cartaoId))
    .get()
  if (!cartao) throw new Error(`Cartão ${fatura.cartaoId} não encontrado`)

  // Próximo fechamento: próxima ocorrência do dia, estritamente após o fechamento atual.
  const { dataFechamento, dataVencimento, mesReferencia } = datasDaFatura(
    cartao,
    fatura.dataFechamento,
    false,
  )
  return criarOuObterFatura(db, {
    cartaoId: fatura.cartaoId,
    mesReferencia,
    dataFechamento,
    dataVencimento,
  })
}

/**
 * Fatura do cartão para um vencimento `YYYY-MM-DD` (mês de referência = mês do
 * vencimento). Usada na importação por CSV. Se não existir, cria: o vencimento vem do
 * extrato (confiável) e o fechamento é derivado do dia de fechamento do cartão — no mesmo
 * mês se `diaFechamento <= dia do vencimento`, senão no mês anterior.
 */
export function obterFaturaDoVencimento(db: Db, cartaoId: number, vencimento: string): Fatura {
  const mesReferencia = vencimento.slice(0, 7)
  const existente = db
    .select()
    .from(schema.fatura)
    .where(and(eq(schema.fatura.cartaoId, cartaoId), eq(schema.fatura.mesReferencia, mesReferencia)))
    .get()
  if (existente) return existente

  const cartao = db.select().from(schema.cartao).where(eq(schema.cartao.id, cartaoId)).get()
  if (!cartao) throw new Error(`Cartão ${cartaoId} não encontrado`)

  const [ano, mes] = vencimento.split('-').map(Number) as [number, number, number]
  const diaVenc = Number(vencimento.slice(8, 10))
  let fechAno = ano
  let fechMes = mes
  if (cartao.diaFechamento > diaVenc) {
    fechMes = mes === 1 ? 12 : mes - 1
    fechAno = mes === 1 ? ano - 1 : ano
  }
  const fechDia = Math.min(cartao.diaFechamento, ultimoDiaDoMes(fechAno, fechMes))
  const dataFechamento = `${fechAno}-${String(fechMes).padStart(2, '0')}-${String(fechDia).padStart(2, '0')}`

  return criarOuObterFatura(db, { cartaoId, mesReferencia, dataFechamento, dataVencimento: vencimento })
}

/**
 * Total da fatura: soma das parcelas de compras **ativas** (0 se vazia).
 * Compras arquivadas (soft delete) ficam de fora — é o que corrige o estorno
 * negativo do Nubank, que entra como linha e some do total ao ser arquivado.
 */
export function totalFatura(db: Db, faturaId: number): number {
  const linha = db
    .select({
      total: sql<number>`coalesce(sum(${schema.parcela.valorCentavos}), 0)`,
    })
    .from(schema.parcela)
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .where(and(eq(schema.parcela.faturaId, faturaId), isNull(schema.compra.arquivadaEm)))
    .get()
  return linha?.total ?? 0
}

export interface LancamentoDaFatura {
  parcelaId: number
  compraId: number
  descricao: string
  tituloOriginal: string | null
  categoria: string
  numero: number
  numParcelas: number
  valorCentavos: number
  // Divisão (quem me deve) desta linha; 0 quando não há divisão.
  divididoCentavos: number // soma de todas as divisões
  aReceberCentavos: number // soma das divisões em aberto
}

/**
 * Lançamentos de uma fatura: cada parcela em join com a compra e a categoria.
 * Ordenados por compra e número da parcela. Por padrão só compras **ativas**;
 * `arquivados: true` devolve só as arquivadas (seção "Arquivados").
 */
export function lancamentosDaFatura(
  db: Db,
  faturaId: number,
  opcoes: { arquivados?: boolean } = {},
): LancamentoDaFatura[] {
  const filtroArquivo = opcoes.arquivados
    ? sql`${schema.compra.arquivadaEm} is not null`
    : isNull(schema.compra.arquivadaEm)
  return db
    .select({
      parcelaId: schema.parcela.id,
      compraId: schema.compra.id,
      descricao: schema.compra.descricao,
      tituloOriginal: schema.compra.tituloOriginal,
      categoria: schema.categoria.nome,
      numero: schema.parcela.numero,
      numParcelas: schema.compra.numParcelas,
      valorCentavos: schema.parcela.valorCentavos,
      // Subconsultas por parcela: evitam duplicar linhas no join com divisao.
      divididoCentavos: sql<number>`coalesce((select sum(d.valor_centavos) from divisao d where d.parcela_id = ${schema.parcela.id}), 0)`,
      aReceberCentavos: sql<number>`coalesce((select sum(d.valor_centavos) from divisao d where d.parcela_id = ${schema.parcela.id} and d.recebido_em is null), 0)`,
    })
    .from(schema.parcela)
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .innerJoin(schema.categoria, eq(schema.categoria.id, schema.compra.categoriaId))
    .where(and(eq(schema.parcela.faturaId, faturaId), filtroArquivo))
    .orderBy(asc(schema.compra.id), asc(schema.parcela.numero))
    .all()
}

/** Lançamentos arquivados de uma fatura (atalho para a seção "Arquivados"). */
export function lancamentosArquivadosDaFatura(db: Db, faturaId: number): LancamentoDaFatura[] {
  return lancamentosDaFatura(db, faturaId, { arquivados: true })
}

/**
 * Limite disponível do cartão: `limite_centavos` menos a soma das parcelas em
 * faturas **não pagas** (aberta, fechadas não pagas e futuras).
 */
export function limiteDisponivel(db: Db, cartaoId: number): number {
  const cartao = db
    .select({ limite: schema.cartao.limiteCentavos })
    .from(schema.cartao)
    .where(eq(schema.cartao.id, cartaoId))
    .get()
  if (!cartao) throw new Error(`Cartão ${cartaoId} não encontrado`)

  const comprometido = db
    .select({ total: sql<number>`coalesce(sum(${schema.parcela.valorCentavos}), 0)` })
    .from(schema.parcela)
    .innerJoin(schema.fatura, eq(schema.fatura.id, schema.parcela.faturaId))
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .where(
      and(
        eq(schema.fatura.cartaoId, cartaoId),
        isNull(schema.fatura.pagaEm),
        isNull(schema.compra.arquivadaEm),
      ),
    )
    .get()

  return cartao.limite - (comprometido?.total ?? 0)
}

export interface LancamentoRecente {
  compraId: number
  descricao: string
  categoria: string
  numParcelas: number
  valorTotalCentavos: number
}

/** Últimas compras do cartão (por id desc), com a categoria. */
export function ultimosLancamentos(db: Db, cartaoId: number, limite: number): LancamentoRecente[] {
  return db
    .select({
      compraId: schema.compra.id,
      descricao: schema.compra.descricao,
      categoria: schema.categoria.nome,
      numParcelas: schema.compra.numParcelas,
      valorTotalCentavos: schema.compra.valorTotalCentavos,
    })
    .from(schema.compra)
    .innerJoin(schema.categoria, eq(schema.categoria.id, schema.compra.categoriaId))
    .where(and(eq(schema.compra.cartaoId, cartaoId), isNull(schema.compra.arquivadaEm)))
    .orderBy(desc(schema.compra.id))
    .limit(limite)
    .all()
}
