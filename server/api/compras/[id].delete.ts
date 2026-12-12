import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { compra } from '../../db/schema'

// Exclui uma compra; o cascade remove as parcelas. Faturas vazias permanecem.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const apagada = db.delete(compra).where(eq(compra.id, id)).returning().get()
  if (!apagada) {
    throw createError({ statusCode: 404, statusMessage: 'Compra não encontrada' })
  }

  setResponseStatus(event, 204)
  return null
})
