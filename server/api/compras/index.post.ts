import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { categoria, fatura } from '../../db/schema'
import { criarCompra } from '../../utils/compra'
import { validarDadosCompra } from '../../utils/validacaoCompra'

// Cria uma compra (e suas parcelas).
export default defineEventHandler(async (event) => {
  const r = validarDadosCompra(await readBody(event))
  if (!r.valido) throw createError({ statusCode: 400, statusMessage: r.erro })

  const db = useDb()
  if (!db.select().from(categoria).where(eq(categoria.id, r.dados.categoriaId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Categoria não encontrada' })
  }
  if (!db.select().from(fatura).where(eq(fatura.id, r.dados.faturaId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Fatura não encontrada' })
  }

  const criada = criarCompra(db, r.dados)
  setResponseStatus(event, 201)
  return criada
})
