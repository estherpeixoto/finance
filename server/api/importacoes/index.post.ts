import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { cartao } from '../../db/schema'
import { obterImportador } from '../../utils/importadores'
import { importarLancamentos } from '../../utils/importacao'

// Importa uma fatura (CSV ou xlsx) para um cartão. Idempotente (não reimporta duplicados).
// O vencimento define a fatura-alvo: vem do corpo ou, se o arquivo o traz (Itaú), dele.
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

  const conteudo = typeof corpo.conteudo === 'string' ? corpo.conteudo : ''
  if (!conteudo.trim()) {
    throw createError({ statusCode: 400, statusMessage: 'Arquivo vazio' })
  }

  const db = useDb()
  if (!db.select().from(cartao).where(eq(cartao.id, cartaoId)).get()) {
    throw createError({ statusCode: 400, statusMessage: 'Cartão não encontrado' })
  }

  let linhas, ignoradas, vencimentoDetectado
  try {
    ({ linhas, ignoradas, vencimentoDetectado } = importador.parse(conteudo))
  }
  catch (e) {
    const msg = e instanceof Error ? e.message : 'Não foi possível ler o arquivo'
    throw createError({ statusCode: 400, statusMessage: msg })
  }
  if (!linhas.length) {
    throw createError({ statusCode: 400, statusMessage: 'Nenhum lançamento reconhecido no arquivo' })
  }

  // Vencimento: o informado tem prioridade; senão, o detectado no arquivo.
  const vencimentoCorpo = typeof corpo.vencimento === 'string' ? corpo.vencimento.trim() : ''
  const vencimento = vencimentoCorpo || vencimentoDetectado || ''
  if (!/^\d{4}-\d{2}-\d{2}$/.test(vencimento)) {
    throw createError({ statusCode: 400, statusMessage: 'Vencimento deve ser YYYY-MM-DD' })
  }

  const { importados, duplicados } = importarLancamentos(db, { cartaoId, vencimento, origem, linhas })
  return { importados, duplicados, ignoradas, total: linhas.length, vencimento }
})
