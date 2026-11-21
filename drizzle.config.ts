import { defineConfig } from 'drizzle-kit'

// Config do Drizzle Kit. As tabelas em server/db/schema.ts entram na Fase 2;
// por ora o schema está vazio e `db:generate` não produz migration.
export default defineConfig({
  dialect: 'sqlite',
  schema: './server/db/schema.ts',
  out: './server/db/migrations',
  dbCredentials: {
    url: process.env.DATABASE_PATH ?? './.data/app.sqlite',
  },
})
