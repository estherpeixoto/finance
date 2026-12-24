import { and, eq, ne } from 'drizzle-orm'
import { useDb } from '../../db'
import { contaFixa } from '../../db/schema'
import { validarDadosContaFixa } from '../../utils/validacaoContaFixa'

// Edita uma conta fixa (template). Não mexe nas ocorrências já geradas.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const resultado = validarDadosContaFixa(await readBody(event))
  if (!resultado.valido) {
    throw createError({ statusCode: 400, statusMessage: resultado.erro })
  }

  const db = useDb()
  const conflito = db
    .select({ id: contaFixa.id })
    .from(contaFixa)
    .where(and(eq(contaFixa.descricao, resultado.dados.descricao), ne(contaFixa.id, id)))
    .get()
  if (conflito) {
    throw createError({ statusCode: 409, statusMessage: 'Já existe uma conta com essa descrição' })
  }

  const atualizada = db
    .update(contaFixa)
    .set(resultado.dados)
    .where(eq(contaFixa.id, id))
    .returning()
    .get()
  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Conta não encontrada' })
  }
  return atualizada
})
