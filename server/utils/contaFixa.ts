// Contas fixas da casa (docs/modelo-dados.md).
//
// Um `conta_fixa` é o template recorrente; `conta_mensal` é a ocorrência de um mês
// (faz o papel da `parcela` na fatura). `statusContaMensal` é pura; `contasDoMes`
// lê/cria no banco e recebe o `db` por parâmetro (injeção) para ser testável — o
// chamador real passa `useDb()`. Mesmo padrão de `faturaAberta` em `fatura.ts`.
import { and, asc, eq, isNull, sql } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import type { ContaMensal } from '../db/schema'
import { ultimoDiaDoMes } from './datas'
import { copiarDivisaoParaNovoMes } from './divisaoConta'

type Db = BetterSQLite3Database<typeof schema>

export type StatusContaMensal = 'a vencer' | 'vencida' | 'paga'

/** Status derivado (nunca gravado): `paga_em` manda; senão vencida/a vencer pela data. */
export function statusContaMensal(
  conta: Pick<ContaMensal, 'pagaEm' | 'dataVencimento'>,
  hoje: string,
): StatusContaMensal {
  if (conta.pagaEm) return 'paga'
  // Comparação lexicográfica de YYYY-MM-DD = cronológica.
  if (conta.dataVencimento < hoje) return 'vencida'
  return 'a vencer'
}

/** Vencimento (`YYYY-MM-DD`) do dia dentro do mês de referência, com clamp ao último dia. */
export function dataVencimentoNoMes(mesRef: string, dia: number): string {
  const [ano, mes] = mesRef.split('-').map(Number) as [number, number]
  const d = Math.min(dia, ultimoDiaDoMes(ano, mes))
  return `${mesRef}-${String(d).padStart(2, '0')}`
}

/** Insere a ocorrência; se já existir (único conta+mês), devolve a existente (nunca sobrescreve). */
function criarOuObterContaMensal(db: Db, valores: typeof schema.contaMensal.$inferInsert): ContaMensal {
  const inserida = db
    .insert(schema.contaMensal)
    .values(valores)
    .onConflictDoNothing()
    .returning()
    .get()
  if (inserida) {
    // Mês novo herda a divisão do mês anterior, reescalada p/ o novo valor (persiste).
    copiarDivisaoParaNovoMes(db, inserida)
    return inserida
  }
  return db
    .select()
    .from(schema.contaMensal)
    .where(and(
      eq(schema.contaMensal.contaFixaId, valores.contaFixaId),
      eq(schema.contaMensal.mesReferencia, valores.mesReferencia),
    ))
    .get()!
}

export interface ContaDoMes {
  id: number
  contaFixaId: number
  descricao: string
  categoria: string | null
  diaVencimento: number
  mesReferencia: string
  dataVencimento: string
  valorCentavos: number
  pagaEm: string | null
  status: StatusContaMensal
  divididoCentavos: number // soma das divisões entre pessoas
  aReceberCentavos: number // divisões em aberto (a receber de terceiros)
  suaParteCentavos: number // valor − dividido
}

/**
 * Contas de um mês: para cada `conta_fixa` ativa, materializa (find-or-create) a
 * ocorrência do mês — valor = `valor_padrao`, vencimento do dia no mês. Lazy e
 * idempotente; **nunca sobrescreve** uma ocorrência já existente (o valor editado
 * do mês sobrevive). Devolve ordenado por vencimento.
 */
export function contasDoMes(db: Db, mesRef: string, hoje: string): ContaDoMes[] {
  // Só materializa o mês atual e os futuros. Meses passados apenas leem o que já
  // existe — abrir um mês anterior não deve inventar dívidas retroativas.
  if (mesRef >= hoje.slice(0, 7)) {
    const ativas = db
      .select()
      .from(schema.contaFixa)
      .where(isNull(schema.contaFixa.arquivadaEm))
      .all()

    db.transaction((tx) => {
      for (const cf of ativas) {
        criarOuObterContaMensal(tx, {
          contaFixaId: cf.id,
          mesReferencia: mesRef,
          valorCentavos: cf.valorPadraoCentavos,
          dataVencimento: dataVencimentoNoMes(mesRef, cf.diaVencimento),
        })
      }
    })
  }

  // Lê toda ocorrência do mês, inclusive de contas arquivadas depois: arquivar
  // pausa a geração dos próximos meses, não apaga a dívida que já existia.
  const linhas = db
    .select({
      id: schema.contaMensal.id,
      contaFixaId: schema.contaFixa.id,
      descricao: schema.contaFixa.descricao,
      categoria: schema.categoria.nome,
      diaVencimento: schema.contaFixa.diaVencimento,
      mesReferencia: schema.contaMensal.mesReferencia,
      dataVencimento: schema.contaMensal.dataVencimento,
      valorCentavos: schema.contaMensal.valorCentavos,
      pagaEm: schema.contaMensal.pagaEm,
      divididoCentavos: sql<number>`coalesce(sum(${schema.divisaoConta.valorCentavos}), 0)`,
      aReceberCentavos: sql<number>`coalesce(sum(case when ${schema.divisaoConta.recebidoEm} is null then ${schema.divisaoConta.valorCentavos} else 0 end), 0)`,
    })
    .from(schema.contaMensal)
    .innerJoin(schema.contaFixa, eq(schema.contaFixa.id, schema.contaMensal.contaFixaId))
    .leftJoin(schema.categoria, eq(schema.categoria.id, schema.contaFixa.categoriaId))
    .leftJoin(schema.divisaoConta, eq(schema.divisaoConta.contaMensalId, schema.contaMensal.id))
    .where(eq(schema.contaMensal.mesReferencia, mesRef))
    .groupBy(schema.contaMensal.id)
    .orderBy(asc(schema.contaMensal.dataVencimento), asc(schema.contaFixa.descricao))
    .all()

  return linhas.map(l => ({
    ...l,
    status: statusContaMensal(l, hoje),
    suaParteCentavos: l.valorCentavos - l.divididoCentavos,
  }))
}

export interface TotaisDoMes {
  totalCentavos: number
  pagoCentavos: number
  faltaCentavos: number
  aReceberCentavos: number
}

/** Totais do mês: soma, pago (só as com `paga_em`), o que falta e o a receber de terceiros. */
export function totaisDoMes(contas: ContaDoMes[]): TotaisDoMes {
  const totalCentavos = contas.reduce((a, c) => a + c.valorCentavos, 0)
  const pagoCentavos = contas.reduce((a, c) => a + (c.pagaEm ? c.valorCentavos : 0), 0)
  const aReceberCentavos = contas.reduce((a, c) => a + c.aReceberCentavos, 0)
  return { totalCentavos, pagoCentavos, faltaCentavos: totalCentavos - pagoCentavos, aReceberCentavos }
}
