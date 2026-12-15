import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import * as schema from '../../db/schema'
import { resumoDivisaoParcela } from '../../utils/divisao'

// Detalhe de um lançamento (parcela): dados da compra + fatura + resumo da divisão.
// Alimenta a página de detalhe (/lancamentos/[parcelaId]), que carrega sozinha.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const linha = db
    .select({
      parcelaId: schema.parcela.id,
      numero: schema.parcela.numero,
      valorCentavos: schema.parcela.valorCentavos,
      compraId: schema.compra.id,
      descricao: schema.compra.descricao,
      tituloOriginal: schema.compra.tituloOriginal,
      numParcelas: schema.compra.numParcelas,
      dataCompra: schema.compra.dataCompra,
      origem: schema.compra.origem,
      arquivadaEm: schema.compra.arquivadaEm,
      categoria: schema.categoria.nome,
      faturaId: schema.fatura.id,
      mesReferencia: schema.fatura.mesReferencia,
    })
    .from(schema.parcela)
    .innerJoin(schema.compra, eq(schema.compra.id, schema.parcela.compraId))
    .innerJoin(schema.categoria, eq(schema.categoria.id, schema.compra.categoriaId))
    .innerJoin(schema.fatura, eq(schema.fatura.id, schema.parcela.faturaId))
    .where(eq(schema.parcela.id, id))
    .get()

  if (!linha) {
    throw createError({ statusCode: 404, statusMessage: 'Lançamento não encontrado' })
  }

  return {
    parcelaId: linha.parcelaId,
    numero: linha.numero,
    valorCentavos: linha.valorCentavos,
    compra: {
      id: linha.compraId,
      descricao: linha.descricao,
      tituloOriginal: linha.tituloOriginal,
      numParcelas: linha.numParcelas,
      dataCompra: linha.dataCompra,
      origem: linha.origem,
      arquivada: linha.arquivadaEm !== null,
      arquivadaEm: linha.arquivadaEm,
      categoria: linha.categoria,
    },
    fatura: { id: linha.faturaId, mesReferencia: linha.mesReferencia },
    divisao: resumoDivisaoParcela(db, id),
  }
})
