// "Quanto eu devo, líquido" — a minha linha na tela de Pessoas (escolha da Esther).
//
// Diferente das outras pessoas (que mostram o que ELAS me devem), a minha linha mostra
// TUDO que eu devo menos o que preciso receber de volta:
//   líquido = (faturas em aberto + contas em aberto) − (a receber de todos)
//
// - Faturas: parcelas de compras não arquivadas em faturas **não pagas** (todos os meses;
//   inclui parcelas futuras de um parcelamento e compras que NÃO foram divididas).
// - Contas: ocorrências **não pagas** até o **mês seguinte** ao atual (mesmo horizonte do
//   "a receber" de contas; +2 em diante não entra).
// - A receber: divisões em aberto (o mesmo total mostrado no topo da tela). Conta mesmo as
//   divisões de faturas/contas já pagas — é dinheiro que ainda vou receber.
import { and, eq, isNull, lte, sql } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import { mesSeguinte } from './datas'

type Db = BetterSQLite3Database<typeof schema>

export interface MeuResumo {
  devoCentavos: number // faturas não pagas + contas não pagas (até o mês seguinte)
  aReceberCentavos: number // o que os outros me devem (em aberto) — igual ao total do topo
  liquidoCentavos: number // devo − a receber (negativo = tenho mais a receber do que a pagar)
}

function soma(db: Db, query: { get: () => { t: number } | undefined }): number {
  return query.get()?.t ?? 0
}

export function meuResumo(db: Db, mesAtual: string): MeuResumo {
  const limite = mesSeguinte(mesAtual)

  const devoFaturas = soma(db, db
    .select({ t: sql<number>`coalesce(sum(${schema.parcela.valorCentavos}), 0)` })
    .from(schema.parcela)
    .innerJoin(schema.fatura, eq(schema.fatura.id, schema.parcela.faturaId))
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .where(and(isNull(schema.fatura.pagaEm), isNull(schema.compra.arquivadaEm))))

  const devoContas = soma(db, db
    .select({ t: sql<number>`coalesce(sum(${schema.contaMensal.valorCentavos}), 0)` })
    .from(schema.contaMensal)
    .where(and(isNull(schema.contaMensal.pagaEm), lte(schema.contaMensal.mesReferencia, limite))))

  const aReceberFaturas = soma(db, db
    .select({ t: sql<number>`coalesce(sum(${schema.divisao.valorCentavos}), 0)` })
    .from(schema.divisao)
    .innerJoin(schema.parcela, eq(schema.parcela.id, schema.divisao.parcelaId))
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .where(and(isNull(schema.divisao.recebidoEm), isNull(schema.compra.arquivadaEm))))

  const aReceberContas = soma(db, db
    .select({ t: sql<number>`coalesce(sum(${schema.divisaoConta.valorCentavos}), 0)` })
    .from(schema.divisaoConta)
    .innerJoin(schema.contaMensal, eq(schema.contaMensal.id, schema.divisaoConta.contaMensalId))
    .where(and(isNull(schema.divisaoConta.recebidoEm), lte(schema.contaMensal.mesReferencia, limite))))

  const devo = devoFaturas + devoContas
  const aReceber = aReceberFaturas + aReceberContas
  return { devoCentavos: devo, aReceberCentavos: aReceber, liquidoCentavos: devo - aReceber }
}
