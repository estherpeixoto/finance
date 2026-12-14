// Criação/edição de compras (docs/modelo-dados.md → "Criar compra").
//
// Uma compra se divide em parcelas: divisão inteira e o resto vai na parcela 1.
// A parcela 1 cai na fatura escolhida; as demais nas faturas seguintes do mesmo
// cartão (criadas se preciso via `proximaFatura`). Tudo em transação.
import { eq } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import type { Compra, Fatura } from '../db/schema'
import { hojeEmSaoPaulo } from './datas'
import { proximaFatura } from './fatura'
import type { DadosCompra } from './validacaoCompra'

type Db = BetterSQLite3Database<typeof schema>

/** Cria as parcelas de uma compra, distribuindo-as pelas faturas. */
function inserirParcelas(
  tx: Db,
  compraId: number,
  valorTotalCentavos: number,
  numParcelas: number,
  faturaInicial: Fatura,
) {
  const base = Math.floor(valorTotalCentavos / numParcelas)
  const resto = valorTotalCentavos - base * numParcelas

  const linhas: (typeof schema.parcela.$inferInsert)[] = []
  let faturaAtual = faturaInicial
  for (let numero = 1; numero <= numParcelas; numero++) {
    if (numero > 1) faturaAtual = proximaFatura(tx, faturaAtual)
    linhas.push({
      compraId,
      faturaId: faturaAtual.id,
      numero,
      valorCentavos: numero === 1 ? base + resto : base,
    })
  }
  tx.insert(schema.parcela).values(linhas).run()
}

function carregarFatura(tx: Db, faturaId: number): Fatura {
  const f = tx.select().from(schema.fatura).where(eq(schema.fatura.id, faturaId)).get()
  if (!f) throw new Error(`Fatura ${faturaId} não encontrada`)
  return f
}

/** Cria uma compra e suas parcelas, em transação. Deriva o cartão da fatura. */
export function criarCompra(db: Db, dados: DadosCompra): Compra {
  return db.transaction((tx) => {
    const faturaInicial = carregarFatura(tx, dados.faturaId)
    const compraRow = tx
      .insert(schema.compra)
      .values({
        cartaoId: faturaInicial.cartaoId,
        descricao: dados.descricao,
        categoriaId: dados.categoriaId,
        valorTotalCentavos: dados.valorTotalCentavos,
        numParcelas: dados.numParcelas,
        dataCompra: dados.dataCompra,
      })
      .returning()
      .get()

    inserirParcelas(tx, compraRow.id, dados.valorTotalCentavos, dados.numParcelas, faturaInicial)
    return compraRow
  })
}

/** Edita uma compra: atualiza os campos e recria as parcelas. Em transação. */
export function editarCompra(db: Db, id: number, dados: DadosCompra): Compra {
  return db.transaction((tx) => {
    const existente = tx.select().from(schema.compra).where(eq(schema.compra.id, id)).get()
    if (!existente) throw new Error(`Compra ${id} não encontrada`)

    const faturaInicial = carregarFatura(tx, dados.faturaId)

    tx.delete(schema.parcela).where(eq(schema.parcela.compraId, id)).run()

    const atualizada = tx
      .update(schema.compra)
      .set({
        cartaoId: faturaInicial.cartaoId,
        descricao: dados.descricao,
        categoriaId: dados.categoriaId,
        valorTotalCentavos: dados.valorTotalCentavos,
        numParcelas: dados.numParcelas,
        dataCompra: dados.dataCompra,
      })
      .where(eq(schema.compra.id, id))
      .returning()
      .get()

    inserirParcelas(tx, id, dados.valorTotalCentavos, dados.numParcelas, faturaInicial)
    return atualizada
  })
}

/**
 * Arquiva (soft delete) ou desarquiva uma compra.
 * `arquivar=true` grava `arquivada_em = hoje (America/Sao_Paulo)`; `false` grava null.
 * A linha e a `importacao_chave` permanecem — reimportar o CSV não a ressuscita.
 * Arquivada sai do total da fatura, do limite e dos lançamentos ativos.
 */
export function arquivarCompra(db: Db, id: number, arquivar: boolean): Compra {
  const atualizada = db
    .update(schema.compra)
    .set({ arquivadaEm: arquivar ? hojeEmSaoPaulo() : null })
    .where(eq(schema.compra.id, id))
    .returning()
    .get()
  if (!atualizada) throw new Error(`Compra ${id} não encontrada`)
  return atualizada
}
