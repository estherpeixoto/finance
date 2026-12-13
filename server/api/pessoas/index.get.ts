import { asc } from 'drizzle-orm'
import { useDb } from '../../db'
import { pessoa } from '../../db/schema'

// Lista as pessoas cadastradas (para os seletores de divisão).
export default defineEventHandler(() => {
  const db = useDb()
  return db.select().from(pessoa).orderBy(asc(pessoa.nome)).all()
})
