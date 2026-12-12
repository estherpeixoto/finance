import { asc } from 'drizzle-orm'
import { useDb } from '../../db'
import { categoria } from '../../db/schema'

// Lista as categorias (para as pills do formulário).
export default defineEventHandler(() => {
  const db = useDb()
  return db.select().from(categoria).orderBy(asc(categoria.id)).all()
})
