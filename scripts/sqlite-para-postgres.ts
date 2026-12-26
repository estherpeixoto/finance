// Exporta os DADOS do SQLite (.data/app.sqlite) como INSERTs que o PostgreSQL carrega.
//
// O schema (tabelas, índices, FKs) é criado pelas migrations da API em Laravel Rust
// (`api/database/migrations/`), não por este script. Aqui só saem os dados, na ordem
// das FKs, preservando os `id`, e um `setval` por tabela para novos inserts
// continuarem do próximo id. Datas continuam text (YYYY-MM-DD) e dinheiro continua
// integer (centavos). Usa só o `better-sqlite3` que já existe (sem dep nova).
//
// Ordem do corte (uma vez, quando a API Rust assumir):
//   1) criar o schema:  (no container da api)  cargo run -- migrate --force
//   2) gerar este .sql: (no container de dev)   pnpm exec tsx scripts/sqlite-para-postgres.ts
//   3) carregar:        podman exec -i finance-postgres psql -U financas -d financas \
//                         -v ON_ERROR_STOP=1 --single-transaction < .data/migracao-postgres.sql
//   4) seed (idempotente): cargo run -- db:seed   (ou o seeder da API)
import { writeFileSync } from 'node:fs'
import Database from 'better-sqlite3'

const DB_PATH = process.env.DATABASE_PATH ?? './.data/app.sqlite'
const SAIDA = process.argv[2] ?? './.data/migracao-postgres.sql'

// Colunas por tabela (ordem) e quais são inteiras. O resto é text/null.
type Spec = { nome: string; colunas: string[]; inteiras: string[] }
const TABELAS: Spec[] = [
  { nome: 'categoria', colunas: ['id', 'nome'], inteiras: ['id'] },
  {
    nome: 'cartao',
    colunas: ['id', 'nome', 'cor', 'limite_centavos', 'dia_fechamento', 'dia_vencimento', 'criado_em'],
    inteiras: ['id', 'limite_centavos', 'dia_fechamento', 'dia_vencimento'],
  },
  { nome: 'pessoa', colunas: ['id', 'nome', 'criado_em'], inteiras: ['id'] },
  {
    nome: 'fatura',
    colunas: ['id', 'cartao_id', 'mes_referencia', 'data_fechamento', 'data_vencimento', 'paga_em'],
    inteiras: ['id', 'cartao_id'],
  },
  {
    nome: 'compra',
    colunas: ['id', 'cartao_id', 'descricao', 'categoria_id', 'valor_total_centavos', 'num_parcelas', 'data_compra', 'criado_em', 'origem', 'titulo_original', 'importacao_chave', 'arquivada_em'],
    inteiras: ['id', 'cartao_id', 'categoria_id', 'valor_total_centavos', 'num_parcelas'],
  },
  {
    nome: 'parcela',
    colunas: ['id', 'compra_id', 'fatura_id', 'numero', 'valor_centavos'],
    inteiras: ['id', 'compra_id', 'fatura_id', 'numero', 'valor_centavos'],
  },
  {
    nome: 'divisao',
    colunas: ['id', 'parcela_id', 'pessoa_id', 'valor_centavos', 'recebido_em', 'criado_em'],
    inteiras: ['id', 'parcela_id', 'pessoa_id', 'valor_centavos'],
  },
  {
    nome: 'conta_fixa',
    colunas: ['id', 'descricao', 'valor_padrao_centavos', 'dia_vencimento', 'categoria_id', 'arquivada_em', 'criado_em'],
    inteiras: ['id', 'valor_padrao_centavos', 'dia_vencimento', 'categoria_id'],
  },
  {
    nome: 'conta_mensal',
    colunas: ['id', 'conta_fixa_id', 'mes_referencia', 'valor_centavos', 'data_vencimento', 'paga_em'],
    inteiras: ['id', 'conta_fixa_id', 'valor_centavos'],
  },
  {
    nome: 'divisao_conta',
    colunas: ['id', 'conta_mensal_id', 'pessoa_id', 'valor_centavos', 'recebido_em', 'criado_em'],
    inteiras: ['id', 'conta_mensal_id', 'pessoa_id', 'valor_centavos'],
  },
]

function literal(valor: unknown, inteira: boolean): string {
  if (valor === null || valor === undefined) return 'NULL'
  if (inteira) {
    const n = Number(valor)
    if (!Number.isInteger(n)) throw new Error(`valor não inteiro onde se esperava centavos/id: ${String(valor)}`)
    return String(n)
  }
  return `'${String(valor).replaceAll("'", "''")}'`
}

const db = new Database(DB_PATH, { readonly: true })
db.pragma('foreign_keys = ON')
// Lê todas as tabelas num só snapshot: o app pode estar gravando ao mesmo tempo,
// e sem isto uma edição entre ler `compra` e `parcela` exportaria estado misto.
db.exec('BEGIN')

const partes: string[] = []
partes.push('-- Dados do SQLite para o schema criado pelas migrations da API (Laravel Rust).')
partes.push('-- Carregar com: psql ... -v ON_ERROR_STOP=1 --single-transaction < este-arquivo.sql')
partes.push('-- Rodar DEPOIS de `cargo run -- migrate` (as tabelas já devem existir e estar vazias).')
partes.push('')

for (const t of TABELAS) {
  const inteiras = new Set(t.inteiras)
  const linhas = db.prepare(`SELECT ${t.colunas.map(c => `"${c}"`).join(', ')} FROM "${t.nome}" ORDER BY id`).all() as Record<string, unknown>[]
  partes.push(`-- ${t.nome}: ${linhas.length} linha(s)`)
  if (linhas.length > 0) {
    const valores = linhas.map((row) => {
      const cells = t.colunas.map(c => literal(row[c], inteiras.has(c)))
      return `  (${cells.join(', ')})`
    })
    partes.push(`INSERT INTO ${t.nome} (${t.colunas.join(', ')}) VALUES\n${valores.join(',\n')};`)
  }
  // Acerta a sequence do id: próximo id = max+1; tabela vazia volta a 1.
  partes.push(
    `SELECT setval(pg_get_serial_sequence('${t.nome}', 'id'), `
    + `(SELECT COALESCE(MAX(id), 1) FROM ${t.nome}), `
    + `(SELECT COUNT(*) > 0 FROM ${t.nome}));`,
  )
  partes.push('')
}

db.exec('COMMIT')
writeFileSync(SAIDA, partes.join('\n'))
db.close()
console.error(`OK: ${SAIDA} gerado (só dados, ${TABELAS.length} tabelas).`)
