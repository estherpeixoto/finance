import { eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { contaFixa } from '../../../db/schema'
import { hojeEmSaoPaulo } from '../../../utils/datas'

// Arquiva (pausa) ou reativa uma conta fixa. Status derivado, ação manual.
// arquivada=true grava arquivada_em = hoje (SP); false grava null.
// Contas arquivadas não geram ocorrências nos próximos meses.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  if (typeof corpo !== 'object' || corpo === null || typeof corpo.arquivada !== 'boolean') {
    throw createError({ statusCode: 400, statusMessage: 'Informe arquivada: true|false' })
  }

  const db = useDb()
  const atualizada = db
    .update(contaFixa)
    .set({ arquivadaEm: corpo.arquivada ? hojeEmSaoPaulo() : null })
    .where(eq(contaFixa.id, id))
    .returning()
    .get()
  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Conta não encontrada' })
  }
  return atualizada
})
