// Importação de lançamentos de uma fatura (CSV de banco) para o modelo do app.
//
// Cada linha do extrato vira um `compra` + uma `parcela` na fatura daquele vencimento.
// A deduplicação usa a chave `origem|titulo_original|valor|data` (índice único em
// `compra.importacao_chave`): reimportar o mesmo extrato não duplica.
import { eq } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import { obterFaturaDoVencimento } from './fatura'
import type { LinhaImportada } from './importadores/nubank'

type Db = BetterSQLite3Database<typeof schema>

export interface DadosImportacao {
  cartaoId: number
  vencimento: string // YYYY-MM-DD (define a fatura-alvo)
  origem: string
  linhas: LinhaImportada[]
}

export interface ResultadoImportacao {
  importados: number
  duplicados: number
}

const CATEGORIA_PADRAO = 'Outros'

/** Garante a categoria padrão dos itens importados e devolve seu id. */
function categoriaPadrao(tx: Db): number {
  tx.insert(schema.categoria).values({ nome: CATEGORIA_PADRAO }).onConflictDoNothing().run()
  return tx.select().from(schema.categoria).where(eq(schema.categoria.nome, CATEGORIA_PADRAO)).get()!.id
}

function chaveImportacao(origem: string, l: LinhaImportada): string {
  return `${origem}|${l.tituloOriginal}|${l.valorCentavos}|${l.dataCompra}`
}

/** Importa as linhas na fatura do vencimento. Idempotente. Em transação. */
export function importarLancamentos(db: Db, dados: DadosImportacao): ResultadoImportacao {
  return db.transaction((tx) => {
    const fatura = obterFaturaDoVencimento(tx, dados.cartaoId, dados.vencimento)
    const categoriaId = categoriaPadrao(tx)

    let importados = 0
    let duplicados = 0

    for (const l of dados.linhas) {
      const compraRow = tx
        .insert(schema.compra)
        .values({
          cartaoId: dados.cartaoId,
          descricao: l.tituloBase, // nome fantasia inicial; editável depois
          categoriaId,
          valorTotalCentavos: l.valorCentavos,
          numParcelas: l.parcelaTotal,
          dataCompra: l.dataCompra,
          origem: dados.origem,
          tituloOriginal: l.tituloOriginal,
          importacaoChave: chaveImportacao(dados.origem, l),
        })
        .onConflictDoNothing({ target: schema.compra.importacaoChave })
        .returning()
        .get()

      if (!compraRow) {
        duplicados++ // já importado antes (mesma chave)
        continue
      }

      tx.insert(schema.parcela)
        .values({
          compraId: compraRow.id,
          faturaId: fatura.id,
          numero: l.parcelaAtual,
          valorCentavos: l.valorCentavos,
        })
        .run()
      importados++
    }

    return { importados, duplicados }
  })
}
