import { useDb } from '../../db'
import { atualizarDivisaoConta } from '../../utils/divisaoConta'

// Atualiza o valor de uma divisão de conta: { valorCentavos }.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  const valorCentavos = corpo?.valorCentavos
  if (typeof valorCentavos !== 'number' || !Number.isInteger(valorCentavos) || valorCentavos <= 0) {
    throw createError({ statusCode: 400, statusMessage: 'Valor deve ser um inteiro em centavos > 0' })
  }

  try {
    return atualizarDivisaoConta(useDb(), id, valorCentavos)
  }
  catch (e) {
    const msg = (e as Error).message
    throw createError({ statusCode: /não encontrada/.test(msg) ? 404 : 400, statusMessage: msg })
  }
})
