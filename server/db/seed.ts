// Seed das categorias fixas (docs/modelo-dados.md). Idempotente: apoia-se no
// índice único de `categoria.nome` + onConflictDoNothing, então rodar de novo
// não duplica. Execute com `pnpm db:seed` (após `pnpm db:migrate`).
import { useDb } from './index'
import { categoria } from './schema'

const NOMES = ['Alimentação', 'Transporte', 'Casa', 'Lazer', 'Saúde', 'Outros']

function seed() {
  const db = useDb()

  db.insert(categoria)
    .values(NOMES.map((nome) => ({ nome })))
    .onConflictDoNothing()
    .run()

  const total = db.select().from(categoria).all().length
  console.log(`Seed de categorias OK. Total no banco: ${total}.`)
}

seed()
