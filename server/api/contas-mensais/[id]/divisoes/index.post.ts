import { useDb } from '../../../../db'
import { criarDivisaoConta } from '../../../../utils/divisaoConta'
import { validarDadosDivisao } from '../../../../utils/validacaoDivisao'

// Adiciona uma divisão a uma conta do mês: { pessoaId | nome, valorCentavos }.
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
    return criarDivisaoConta(useDb(), id, v.dados)
  }
  catch (e) {
    const msg = (e as Error).message
    throw createError({ statusCode: /não encontrada/.test(msg) ? 404 : 400, statusMessage: msg })
  }
})
