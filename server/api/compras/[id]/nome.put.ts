import { eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { compra } from '../../../db/schema'

// Atualiza só o nome "fantasia" (descricao) de um lançamento, sem recriar parcelas.
// Mantém o vínculo com o título original importado.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  const descricao = typeof corpo?.descricao === 'string' ? corpo.descricao.trim() : ''
  if (!descricao) {
    throw createError({ statusCode: 400, statusMessage: 'Descrição é obrigatória' })
  }

  const db = useDb()
  const atualizada = db
    .update(compra)
    .set({ descricao })
    .where(eq(compra.id, id))
    .returning()
    .get()

  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Lançamento não encontrado' })
  }
  return atualizada
})
