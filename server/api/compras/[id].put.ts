import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { categoria, compra, fatura } from '../../db/schema'
import { editarCompra } from '../../utils/compra'
import { validarDadosCompra } from '../../utils/validacaoCompra'

// Edita uma compra (recria as parcelas).
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const r = validarDadosCompra(await readBody(event))
  if (!r.valido) throw createError({ statusCode: 400, statusMessage: r.erro })

  const db = useDb()
  if (!db.select().from(compra).where(eq(compra.id, id)).get()) {
    throw createError({ statusCode: 404, statusMessage: 'Compra não encontrada' })
  }
  if (!db.select().from(categoria).where(eq(categoria.id, r.dados.categoriaId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Categoria não encontrada' })
  }
  if (!db.select().from(fatura).where(eq(fatura.id, r.dados.faturaId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Fatura não encontrada' })
  }

  return editarCompra(db, id, r.dados)
})
