import { mkdirSync } from 'node:fs'
import { dirname } from 'node:path'
import { defineConfig } from 'drizzle-kit'

const DB_PATH = process.env.DATABASE_PATH ?? './.data/app.sqlite'

// O drizzle-kit abre o SQLite direto (sem passar pelo useDb), e o better-sqlite3
// não cria a pasta. Garante o diretório (ex.: .data/) para `db:migrate` funcionar
// num checkout novo, antes de o servidor subir.
mkdirSync(dirname(DB_PATH), { recursive: true })

export default defineConfig({
  dialect: 'sqlite',
  schema: './server/db/schema.ts',
  out: './server/db/migrations',
  dbCredentials: {
    url: DB_PATH,
  },
})
