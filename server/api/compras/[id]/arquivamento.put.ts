import { useDb } from '../../../db'
import { arquivarCompra } from '../../../utils/compra'

// Arquiva/desarquiva um lançamento (soft delete). É ação manual do domínio.
// arquivar=true grava arquivada_em = hoje (America/Sao_Paulo); false grava null.
// Arquivado sai do total da fatura e do limite, mas a linha permanece — reimportar
// o CSV não o ressuscita.
export default defineEventHandler(async (event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const corpo = await readBody(event) as Record<string, unknown> | null
  if (typeof corpo !== 'object' || corpo === null || typeof corpo.arquivar !== 'boolean') {
    throw createError({ statusCode: 400, statusMessage: 'Informe arquivar: true|false' })
  }

  const db = useDb()
  try {
    return arquivarCompra(db, id, corpo.arquivar)
  }
  catch (e) {
    const msg = e instanceof Error ? e.message : 'Erro ao arquivar'
    throw createError({ statusCode: /não encontrada/.test(msg) ? 404 : 400, statusMessage: msg })
  }
})
