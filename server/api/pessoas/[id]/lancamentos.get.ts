import { useDb } from '../../../db'
import { hojeEmSaoPaulo } from '../../../utils/datas'
import { relatorioDaPessoa } from '../../../utils/relatorioPessoa'

// Relatório do que uma pessoa deve (divisões em aberto de faturas + contas da casa),
// agrupado por mês. O total bate com o mostrado na lista de /pessoas.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id) || id <= 0) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const mesAtual = hojeEmSaoPaulo().slice(0, 7)
  try {
    return relatorioDaPessoa(db, id, mesAtual)
  }
  catch (e) {
    throw createError({ statusCode: 404, statusMessage: (e as Error).message })
  }
})
