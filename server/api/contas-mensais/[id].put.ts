import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { contaMensal } from '../../db/schema'
import { reescalarDivisaoAoMudarValor } from '../../utils/divisaoConta'

// Edita o valor da ocorrência de um mês (a conta variou). Só o valor do mês; não toca
// no valor-padrão do template. As divisões entre pessoas são reescaladas na mesma
// proporção, para acompanharem o novo valor.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  const valor = corpo?.valorCentavos
  if (typeof valor !== 'number' || !Number.isInteger(valor) || valor <= 0) {
    throw createError({ statusCode: 400, statusMessage: 'Valor deve ser um inteiro em centavos > 0' })
  }

  const db = useDb()
  try {
    return db.transaction((tx) => {
      const atual = tx.select().from(contaMensal).where(eq(contaMensal.id, id)).get()
      if (!atual) {
        throw createError({ statusCode: 404, statusMessage: 'Conta não encontrada' })
      }
      const atualizada = tx
        .update(contaMensal)
        .set({ valorCentavos: valor })
        .where(eq(contaMensal.id, id))
        .returning()
        .get()
      reescalarDivisaoAoMudarValor(tx, id, atual.valorCentavos, valor)
      return atualizada
    })
  }
  catch (e) {
    // Repassa o 404; erro de regra (recebido > novo valor) vira 400.
    if ((e as { statusCode?: number }).statusCode) throw e
    throw createError({ statusCode: 400, statusMessage: (e as Error).message })
  }
})
