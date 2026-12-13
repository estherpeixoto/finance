import { useDb } from '../../../../db'
import { divisoesDaParcela, resumoDivisaoParcela } from '../../../../utils/divisao'

// Divisões de uma linha da fatura (parcela): resumo + itens.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  try {
    return {
      resumo: resumoDivisaoParcela(db, id),
      itens: divisoesDaParcela(db, id),
    }
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
