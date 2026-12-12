import { asc } from 'drizzle-orm'
import { useDb } from '../../db'
import { cartao } from '../../db/schema'

// Lista todos os cartões, mais antigos primeiro.
export default defineEventHandler(() => {
  const db = useDb()
  return db.select().from(cartao).orderBy(asc(cartao.criadoEm), asc(cartao.id)).all()
})
