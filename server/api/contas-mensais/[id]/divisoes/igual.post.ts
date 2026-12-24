import { useDb } from '../../../../db'
import { dividirIgualConta } from '../../../../utils/divisaoConta'

// Divide a conta do mês igualmente entre as pessoas: { pessoaIds: number[], incluirMinhaParte }.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  const pessoaIds = corpo?.pessoaIds
  if (!Array.isArray(pessoaIds) || pessoaIds.some(p => !Number.isInteger(p))) {
    throw createError({ statusCode: 400, statusMessage: 'pessoaIds deve ser uma lista de ids' })
  }
  const incluirMinhaParte = corpo?.incluirMinhaParte !== false // padrão: true

  try {
    return dividirIgualConta(useDb(), id, { pessoaIds: pessoaIds as number[], incluirMinhaParte })
  }
  catch (e) {
    const msg = (e as Error).message
    throw createError({ statusCode: /não encontrada/.test(msg) ? 404 : 400, statusMessage: msg })
  }
})
