import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { fatura } from '../../db/schema'
import { validarDatasFatura } from '../../utils/validacaoFatura'

// Edita as datas de fechamento/vencimento de uma fatura (ajuste de feriado).
// Não altera mes_referencia (identidade da fatura).
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const r = validarDatasFatura(await readBody(event))
  if (!r.valido) throw createError({ statusCode: 400, statusMessage: r.erro })

  const db = useDb()
  const atualizada = db
    .update(fatura)
    .set({ dataFechamento: r.dados.dataFechamento, dataVencimento: r.dados.dataVencimento })
    .where(eq(fatura.id, id))
    .returning()
    .get()

  if (!atualizada) {
    throw createError({ statusCode: 404, statusMessage: 'Fatura não encontrada' })
  }
  return atualizada
})
