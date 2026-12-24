import { useDb } from '../../db'
import { removerDivisaoConta } from '../../utils/divisaoConta'

// Remove uma divisão de conta.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  try {
    removerDivisaoConta(useDb(), id)
    return { ok: true }
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
