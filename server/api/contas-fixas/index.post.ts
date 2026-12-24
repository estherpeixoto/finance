import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { contaFixa } from '../../db/schema'
import { validarDadosContaFixa } from '../../utils/validacaoContaFixa'

// Cria uma conta fixa (template). A descrição é única (o vínculo).
export default defineEventHandler(async (event) => {
  const resultado = validarDadosContaFixa(await readBody(event))
  if (!resultado.valido) {
    throw createError({ statusCode: 400, statusMessage: resultado.erro })
  }

  const db = useDb()
  const existe = db
    .select({ id: contaFixa.id })
    .from(contaFixa)
    .where(eq(contaFixa.descricao, resultado.dados.descricao))
    .get()
  if (existe) {
    throw createError({ statusCode: 409, statusMessage: 'Já existe uma conta com essa descrição' })
  }

  const criada = db.insert(contaFixa).values(resultado.dados).returning().get()
  setResponseStatus(event, 201)
  return criada
})
