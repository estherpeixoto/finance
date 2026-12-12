import { eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { fatura } from '../../../db/schema'
import { hojeEmSaoPaulo } from '../../../utils/datas'

// Marca/desmarca a fatura como paga. É a única ação manual do domínio.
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
  const paga = corpo.paga

  const db = useDb()
  const atualizada = db
    .update(fatura)
    .set({ pagaEm: paga ? hojeEmSaoPaulo() : null })
    .where(eq(fatura.id, id))
    .returning()
    .get()

  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Fatura não encontrada' })
  }
  return atualizada
})
