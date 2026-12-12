import { asc, eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { cartao, fatura } from '../../../db/schema'
import { hojeEmSaoPaulo } from '../../../utils/datas'
import { faturaAberta, statusFatura, totalFatura } from '../../../utils/fatura'

// Faturas de um cartão, com status derivado. Garante que a fatura aberta exista.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const existe = db.select().from(cartao).where(eq(cartao.id, id)).get()
  if (!existe) {
    throw createError({ statusCode: 404, statusMessage: 'Cartão não encontrado' })
  }

  const hoje = hojeEmSaoPaulo()
  faturaAberta(db, id, hoje) // cria a fatura aberta se ainda não existir

  const faturas = db
    .select()
    .from(fatura)
    .where(eq(fatura.cartaoId, id))
    .orderBy(asc(fatura.dataVencimento))
    .all()

  return faturas.map(f => ({
    ...f,
    status: statusFatura(f, hoje),
    totalCentavos: totalFatura(db, f.id),
  }))
})
