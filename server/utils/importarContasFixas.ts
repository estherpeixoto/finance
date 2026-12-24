// Importação de contas fixas por CSV `descricao;valor;data_vencimento` (docs/modelo-dados.md).
//
// Puro e testável. O vínculo/dedup é por `descricao` (única): reimportar atualiza o
// valor-padrão e o dia do template existente, em vez de duplicar. Mesma filosofia da
// importação de fatura, mas aqui o alvo é a `conta_fixa` (template), não a fatura.
import { eq } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'

type Db = BetterSQLite3Database<typeof schema>

export interface LinhaContaCsv {
  descricao: string
  valorPadraoCentavos: number
  diaVencimento: number
}

/** "1800,00" → 180000; "1.800,00" → 180000. Matemática inteira (sem float). null se inválido. */
function parseValor(texto: string): number | null {
  const limpo = texto.trim().replace(/[^\d.,-]/g, '')
  if (!/^-?\d{1,3}(\.\d{3})*(,\d{1,2})?$|^-?\d+(,\d{1,2})?$/.test(limpo)) return null
  const [inteiro, frac = ''] = limpo.replace('-', '').replace(/\./g, '').split(',')
  return Number(inteiro) * 100 + Number((frac + '00').slice(0, 2))
}

/** Dia do vencimento: aceita "25", "2026-12-25" ou "25/12". null se fora de 1–31. */
function parseDia(texto: string): number | null {
  const t = texto.trim()
  let dia: number | null = null
  if (/^\d{1,2}$/.test(t)) dia = Number(t)
  else if (/^\d{4}-\d{2}-\d{2}$/.test(t)) dia = Number(t.slice(8, 10))
  else {
    const m = t.match(/^(\d{1,2})\//)
    if (m) dia = Number(m[1])
  }
  if (dia === null || !Number.isInteger(dia) || dia < 1 || dia > 31) return null
  return dia
}

/**
 * Lê o CSV `descricao;valor;data_vencimento`. Ignora linhas em branco e o cabeçalho
 * (primeira coluna começando com "descri"). Lança erro numa linha malformada.
 */
export function parseContasCsv(texto: string): LinhaContaCsv[] {
  const linhas: LinhaContaCsv[] = []
  for (const bruta of texto.split(/\r?\n/)) {
    const linha = bruta.trim()
    if (!linha) continue

    const campos = linha.split(';')
    const descricao = (campos[0] ?? '').trim()
    if (descricao.toLowerCase().startsWith('descri')) continue // cabeçalho

    if (campos.length < 3) {
      throw new Error(`Linha inválida (esperado "descricao;valor;data_vencimento"): "${linha}"`)
    }
    const valorPadraoCentavos = parseValor(campos[1] ?? '')
    const diaVencimento = parseDia(campos[2] ?? '')
    if (!descricao || valorPadraoCentavos === null || valorPadraoCentavos <= 0 || diaVencimento === null) {
      throw new Error(`Linha inválida: "${linha}"`)
    }
    linhas.push({ descricao, valorPadraoCentavos, diaVencimento })
  }
  return linhas
}

export interface ResultadoImportContas {
  novas: number
  atualizadas: number
  total: number
}

/**
 * Importa as linhas: find-or-create por `descricao`. Existente → atualiza valor-padrão
 * e dia (o vínculo); nova → insere. Idempotente: reimportar não duplica. Em transação.
 */
export function importarContasFixas(db: Db, linhas: LinhaContaCsv[]): ResultadoImportContas {
  return db.transaction((tx) => {
    let novas = 0
    let atualizadas = 0
    for (const l of linhas) {
      const existente = tx
        .select({ id: schema.contaFixa.id })
        .from(schema.contaFixa)
        .where(eq(schema.contaFixa.descricao, l.descricao))
        .get()
      if (existente) {
        tx.update(schema.contaFixa)
          .set({ valorPadraoCentavos: l.valorPadraoCentavos, diaVencimento: l.diaVencimento })
          .where(eq(schema.contaFixa.id, existente.id))
          .run()
        atualizadas++
      }
      else {
        tx.insert(schema.contaFixa)
          .values({ descricao: l.descricao, valorPadraoCentavos: l.valorPadraoCentavos, diaVencimento: l.diaVencimento })
          .run()
        novas++
      }
    }
    return { novas, atualizadas, total: linhas.length }
  })
}
