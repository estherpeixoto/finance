import { eq } from 'drizzle-orm'
import { useDb } from '../../db'
import { pessoa } from '../../db/schema'

// Cadastra uma pessoa (find-or-create pelo nome único — idempotente).
export default defineEventHandler(async (event) => {
  const corpo = await readBody(event) as Record<string, unknown> | null
  const nome = typeof corpo?.nome === 'string' ? corpo.nome.trim() : ''
  if (!nome) {
    throw createError({ statusCode: 400, statusMessage: 'Nome é obrigatório' })
  }

  const db = useDb()
  const existente = db.select().from(pessoa).where(eq(pessoa.nome, nome)).get()
  if (existente) return existente

  return db.insert(pessoa).values({ nome }).returning().get()
})
