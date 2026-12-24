// Harness de banco para testes: SQLite em memória com o schema real aplicado
// pelas migrations versionadas. Cada teste cria o seu, isolado.
import Database from 'better-sqlite3'
import { drizzle } from 'drizzle-orm/better-sqlite3'
import { migrate } from 'drizzle-orm/better-sqlite3/migrator'
import * as schema from '../../server/db/schema'

export type DbDeTeste = ReturnType<typeof criarDbDeTeste>

export function criarDbDeTeste() {
  const sqlite = new Database(':memory:')
  sqlite.pragma('foreign_keys = ON')
  const db = drizzle(sqlite, { schema })
  migrate(db, { migrationsFolder: 'server/db/migrations' })
  return db
}

/** Insere um cartão e devolve a linha criada. Valores padrão razoáveis. */
export function inserirCartao(
  db: DbDeTeste,
  dados: Partial<typeof schema.cartao.$inferInsert> = {},
) {
  return db
    .insert(schema.cartao)
    .values({
      nome: 'Cartão Teste',
      cor: '#000000',
      limiteCentavos: 500000,
      diaFechamento: 15,
      diaVencimento: 25,
      ...dados,
    })
    .returning()
    .get()
}

/** Insere uma categoria e devolve a linha criada. */
export function inserirCategoria(db: DbDeTeste, nome = 'Alimentação') {
  return db.insert(schema.categoria).values({ nome }).returning().get()
}

/** Insere uma conta fixa (template) e devolve a linha criada. */
export function inserirContaFixa(
  db: DbDeTeste,
  dados: Partial<typeof schema.contaFixa.$inferInsert> = {},
) {
  return db
    .insert(schema.contaFixa)
    .values({
      descricao: 'Aluguel',
      valorPadraoCentavos: 180000,
      diaVencimento: 10,
      ...dados,
    })
    .returning()
    .get()
}
