import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { cartao } from '../../db/schema'
import { obterImportador } from '../../utils/importadores'
import { importarLancamentos } from '../../utils/importacao'

// Importa um CSV de fatura para um cartão. Idempotente (não duplica reimportações).
export default defineEventHandler(async (event) => {
  const corpo = await readBody(event) as Record<string, unknown> | null
  if (typeof corpo !== 'object' || corpo === null) {
    throw createError({ statusCode: 400, statusMessage: 'Corpo inválido' })
  }

  const origem = typeof corpo.origem === 'string' ? corpo.origem : ''
  const importador = obterImportador(origem)
  if (!importador) {
    throw createError({ statusCode: 400, statusMessage: 'Banco não suportado' })
  }

  const cartaoId = corpo.cartaoId
  if (typeof cartaoId !== 'number' || !Number.isInteger(cartaoId) || cartaoId <= 0) {
    throw createError({ statusCode: 400, statusMessage: 'Cartão é obrigatório' })
  }

  const vencimento = typeof corpo.vencimento === 'string' ? corpo.vencimento : ''
  if (!/^\d{4}-\d{2}-\d{2}$/.test(vencimento)) {
    throw createError({ statusCode: 400, statusMessage: 'Vencimento deve ser YYYY-MM-DD' })
  }

  const conteudo = typeof corpo.conteudo === 'string' ? corpo.conteudo : ''
  if (!conteudo.trim()) {
    throw createError({ statusCode: 400, statusMessage: 'Arquivo vazio' })
  }

  const db = useDb()
  if (!db.select().from(cartao).where(eq(cartao.id, cartaoId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Cartão não encontrado' })
  }

  const { linhas, ignoradas } = importador.parse(conteudo)
  if (!linhas.length) {
    throw createError({ statusCode: 400, statusMessage: 'Nenhum lançamento reconhecido no arquivo' })
  }

  const { importados, duplicados } = importarLancamentos(db, { cartaoId, vencimento, origem, linhas })
  return { importados, duplicados, ignoradas, total: linhas.length }
})
