import { useDb } from '../../../db'
import { marcarRecebidoConta } from '../../../utils/divisaoConta'

// Marca/desmarca uma divisão de conta como recebida: { recebido: true|false }.
// recebido=true grava recebido_em = hoje (America/Sao_Paulo); false grava null.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  if (typeof corpo?.recebido !== 'boolean') {
    throw createError({ statusCode: 400, statusMessage: 'Informe recebido: true|false' })
  }

  try {
    return marcarRecebidoConta(useDb(), id, corpo.recebido)
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
