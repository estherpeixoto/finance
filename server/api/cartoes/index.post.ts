import { useDb } from '../../db'
import { cartao } from '../../db/schema'
import { validarDadosCartao } from '../../utils/validacaoCartao'

// Cria um cartão.
export default defineEventHandler(async (event) => {
  const resultado = validarDadosCartao(await readBody(event))
  if (!resultado.valido) {
    throw createError({ statusCode: 400, statusMessage: resultado.erro })
  }

  const db = useDb()
  const criado = db.insert(cartao).values(resultado.dados).returning().get()
  setResponseStatus(event, 201)
  return criado
})
