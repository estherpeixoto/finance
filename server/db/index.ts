import { existsSync, mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import Database from 'better-sqlite3'
import { drizzle } from 'drizzle-orm/better-sqlite3'
import * as schema from './schema'

const DB_PATH = process.env.DATABASE_PATH ?? './.data/app.sqlite'

let instance: ReturnType<typeof drizzle<typeof schema>> | null = null

/**
 * Conexão única com o SQLite, reutilizada por todas as rotas em `server/api/`.
 * Cria a pasta `.data/` se preciso e liga WAL + foreign keys.
 */
export function useDb() {
  if (instance) return instance

  const dir = dirname(DB_PATH)
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true })

  const sqlite = new Database(DB_PATH)
  sqlite.pragma('journal_mode = WAL')
  sqlite.pragma('foreign_keys = ON')

  instance = drizzle(sqlite, { schema })
  return instance
}
