import { eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { contaMensal } from '../../../db/schema'
import { hojeEmSaoPaulo } from '../../../utils/datas'

// Marca/desmarca a conta do mês como paga. Única ação manual do domínio.
// paga=true grava paga_em = hoje (America/Sao_Paulo); paga=false grava null.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  if (typeof corpo !== 'object' || corpo === null || typeof corpo.paga !== 'boolean') {
    throw createError({ statusCode: 400, statusMessage: 'Informe paga: true|false' })
  }

  const db = useDb()
  const atualizada = db
    .update(contaMensal)
    .set({ pagaEm: corpo.paga ? hojeEmSaoPaulo() : null })
    .where(eq(contaMensal.id, id))
    .returning()
    .get()
  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Conta não encontrada' })
  }
  return atualizada
})
