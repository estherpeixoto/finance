import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { cartao, fatura } from '../../db/schema'
import { hojeEmSaoPaulo } from '../../utils/datas'
import { lancamentosArquivadosDaFatura, lancamentosDaFatura, statusFatura, totalFatura } from '../../utils/fatura'

// Detalhe de uma fatura: status derivado, total, cartão e lançamentos.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const f = db.select().from(fatura).where(eq(fatura.id, id)).get()
  if (!f) {
    throw createError({ statusCode: 404, statusMessage: 'Fatura não encontrada' })
  }

  const c = db.select().from(cartao).where(eq(cartao.id, f.cartaoId)).get()
  const hoje = hojeEmSaoPaulo()

  return {
    ...f,
    status: statusFatura(f, hoje),
    totalCentavos: totalFatura(db, f.id),
    cartao: c ? { id: c.id, nome: c.nome, cor: c.cor } : null,
    lancamentos: lancamentosDaFatura(db, f.id),
    lancamentosArquivados: lancamentosArquivadosDaFatura(db, f.id),
  }
})
