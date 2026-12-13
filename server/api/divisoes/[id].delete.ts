import { useDb } from '../../db'
import { removerDivisao } from '../../utils/divisao'

// Remove uma divisão.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  try {
    removerDivisao(useDb(), id)
    return { ok: true }
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
