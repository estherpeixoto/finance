import { asc, isNull } from 'drizzle-orm'
import { useDb } from '../../db'
import { contaFixa } from '../../db/schema'

// Lista as contas fixas ativas (templates), em ordem alfabética.
export default defineEventHandler(() => {
  const db = useDb()
  return db
    .select()
    .from(contaFixa)
    .where(isNull(contaFixa.arquivadaEm))
    .orderBy(asc(contaFixa.descricao))
    .all()
})
