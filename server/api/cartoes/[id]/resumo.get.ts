import { asc, eq } from 'drizzle-orm'
import { useDb } from '../../../db'
import { cartao, fatura } from '../../../db/schema'
import { hojeEmSaoPaulo } from '../../../utils/datas'
import {
  faturaAberta,
  limiteDisponivel,
  statusFatura,
  totalFatura,
  ultimosLancamentos,
} from '../../../utils/fatura'

// Resumo da Home: fatura aberta, limite disponível, próximas faturas e últimos lançamentos.
export default defineEventHandler((event) => {
  const id = Number(getRouterParam(event, 'id'))
  if (!Number.isInteger(id)) {
    throw createError({ statusCode: 400, statusMessage: 'id inválido' })
  }

  const db = useDb()
  const c = db.select().from(cartao).where(eq(cartao.id, id)).get()
  if (!c) {
    throw createError({ statusCode: 404, statusMessage: 'Cartão não encontrado' })
  }

  const hoje = hojeEmSaoPaulo()
  const aberta = faturaAberta(db, id, hoje)

  // Faturas não pagas com vencimento após a aberta → próximas + comprometido futuro.
  const futuras = db
    .select()
    .from(fatura)
    .where(eq(fatura.cartaoId, id))
    .orderBy(asc(fatura.dataVencimento))
    .all()
    .filter(f => f.dataVencimento > aberta.dataVencimento && !f.pagaEm)

  const comprometidoFuturoCentavos = futuras.reduce((s, f) => s + totalFatura(db, f.id), 0)

  const proximasFaturas = futuras.slice(0, 3).map(f => ({
    id: f.id,
    mesReferencia: f.mesReferencia,
    totalCentavos: totalFatura(db, f.id),
  }))

  return {
    cartao: { id: c.id, nome: c.nome, cor: c.cor, limiteCentavos: c.limiteCentavos },
    faturaAberta: {
      ...aberta,
      status: statusFatura(aberta, hoje),
      totalCentavos: totalFatura(db, aberta.id),
    },
    limiteDisponivelCentavos: limiteDisponivel(db, id),
    comprometidoFuturoCentavos,
    proximasFaturas,
    ultimosLancamentos: ultimosLancamentos(db, id, 5),
  }
})
