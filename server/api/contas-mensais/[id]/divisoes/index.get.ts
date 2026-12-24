import { useDb } from '../../../../db'
import { divisoesDaConta, resumoDivisaoConta } from '../../../../utils/divisaoConta'

// Divisões de uma conta do mês (conta_mensal): resumo + itens.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  try {
    return {
      resumo: resumoDivisaoConta(db, id),
      itens: divisoesDaConta(db, id),
    }
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
