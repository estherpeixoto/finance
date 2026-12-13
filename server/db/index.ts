import { existsSync, mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import Database from 'better-sqlite3'
import { drizzle } from 'drizzle-orm/better-sqlite3'
import { migrate } from 'drizzle-orm/better-sqlite3/migrator'
import * as schema from './schema'

const DB_PATH = process.env.DATABASE_PATH ?? './.data/app.sqlite'

let instance: ReturnType<typeof drizzle<typeof schema>> | null = null

/**
 * Conexão única com o SQLite, reutilizada por todas as rotas em `server/api/`.
 * Cria a pasta `.data/` se preciso e liga WAL + foreign keys.
 *
 * Em desenvolvimento, aplica as migrations pendentes na primeira conexão, para
 * que o schema nunca fique atrás do código após um `git pull` (evita 500 do tipo
 * "no such column"). Em produção a migração continua sendo passo explícito
 * (`pnpm db:migrate`, rodado no entrypoint do container) — ver `docs/decisoes.md`.
 */
export function useDb() {
  if (instance) return instance

  const dir = dirname(DB_PATH)
  if (!existsSync(dir)) mkdirSync(dir, { recursive: true })

  const sqlite = new Database(DB_PATH)
  sqlite.pragma('journal_mode = WAL')
  sqlite.pragma('foreign_keys = ON')

  instance = drizzle(sqlite, { schema })

  if (import.meta.dev) {
    migrate(instance, { migrationsFolder: 'server/db/migrations' })
  }

  return instance
}
