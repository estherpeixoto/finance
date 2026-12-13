import { useDb } from '../../../../db'
import { dividirIgual } from '../../../../utils/divisao'

// Divide a parcela em partes iguais entre as pessoas informadas.
// Body: { pessoaIds: number[], incluirMinhaParte: boolean }.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  const pessoaIds = Array.isArray(corpo?.pessoaIds) ? corpo.pessoaIds : []
  if (!pessoaIds.length || !pessoaIds.every(p => Number.isInteger(p) && (p as number) > 0)) {
    throw createError({ statusCode: 400, statusMessage: 'Informe as pessoas (pessoaIds)' })
  }
  const incluirMinhaParte = corpo?.incluirMinhaParte === true

  try {
    return dividirIgual(useDb(), id, { pessoaIds: pessoaIds as number[], incluirMinhaParte })
  }
  catch (e) {
    const msg = (e as Error).message
    throw createError({
      statusCode: /não encontrada/.test(msg) ? 404 : 400,
      statusMessage: msg,
    })
  }
})
