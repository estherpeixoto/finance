import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { cartao } from '../../db/schema'
import { validarDadosCartao } from '../../utils/validacaoCartao'

// Edita um cartão existente.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const resultado = validarDadosCartao(await readBody(event))
  if (!resultado.valido) {
    throw createError({ statusCode: 400, statusMessage: resultado.erro })
  }

  const db = useDb()
  const atualizado = db
    .update(cartao)
    .set(resultado.dados)
    .where(eq(cartao.id, id))
    .returning()
    .get()

  if (!atualizado) {
    throw createError({ statusCode: 404, statusMessage: 'Cartão não encontrado' })
  }
  return atualizado
})
