import { useDb } from '../../../../db'
import { criarDivisao } from '../../../../utils/divisao'
import { validarDadosDivisao } from '../../../../utils/validacaoDivisao'

// Adiciona uma divisão a uma parcela: { pessoaId | nome, valorCentavos }.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event)
  const v = validarDadosDivisao(corpo)
  if (!v.valido) {
    throw createError({ statusCode: 400, statusMessage: v.erro })
  }

  try {
    return criarDivisao(useDb(), id, v.dados)
  }
  catch (e) {
    const msg = (e as Error).message
    throw createError({
      statusCode: /não encontrada/.test(msg) ? 404 : 400,
      statusMessage: msg,
    })
  }
})
