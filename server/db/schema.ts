// Schema do banco (Drizzle + SQLite). Regras e campos em docs/modelo-dados.md.
//
// Convenções do domínio:
// - Dinheiro é inteiro em centavos (nunca float).
// - Datas sem hora em text (YYYY-MM-DD), comparadas no fuso America/Sao_Paulo.
// - criado_em é um timestamp informativo (default CURRENT_TIMESTAMP, em UTC).
import { sql } from 'drizzle-orm'
import { integer, sqliteTable, text, uniqueIndex } from 'drizzle-orm/sqlite-core'

export const categoria = sqliteTable('categoria', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  // nome é único para que o seed seja idempotente (onConflictDoNothing).
  nome: text('nome').notNull().unique(),
})

export const cartao = sqliteTable('cartao', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  nome: text('nome').notNull(),
  cor: text('cor').notNull(), // hex, usado na UI
  limiteCentavos: integer('limite_centavos').notNull(),
  diaFechamento: integer('dia_fechamento').notNull(), // 1–31 (validado na API)
  diaVencimento: integer('dia_vencimento').notNull(), // 1–31 (validado na API)
  criadoEm: text('criado_em')
    .notNull()
    .default(sql`CURRENT_TIMESTAMP`),
})

export const fatura = sqliteTable(
  'fatura',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    cartaoId: integer('cartao_id')
      .notNull()
      .references(() => cartao.id),
    mesReferencia: text('mes_referencia').notNull(), // YYYY-MM = mês do vencimento
    dataFechamento: text('data_fechamento').notNull(), // copiada do cartão; editável
    dataVencimento: text('data_vencimento').notNull(), // copiada do cartão; editável
    pagaEm: text('paga_em'), // nullable — única coisa marcada manualmente
  },
  (t) => [uniqueIndex('fatura_cartao_mes_unico').on(t.cartaoId, t.mesReferencia)],
)

export const compra = sqliteTable(
  'compra',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    cartaoId: integer('cartao_id')
      .notNull()
      .references(() => cartao.id),
    // Nome "fantasia" editável. Em itens importados, começa como o título-base do CSV.
    descricao: text('descricao').notNull(),
    categoriaId: integer('categoria_id')
      .notNull()
      .references(() => categoria.id),
    valorTotalCentavos: integer('valor_total_centavos').notNull(),
    numParcelas: integer('num_parcelas').notNull(), // 1–24 (validado na API)
    dataCompra: text('data_compra'), // nullable — informativa, autopreenchida com hoje
    criadoEm: text('criado_em')
      .notNull()
      .default(sql`CURRENT_TIMESTAMP`),
    // Arquivamento (soft delete): null = ativa; preenchida (YYYY-MM-DD) = arquivada.
    // Arquivada sai do total da fatura e do limite, mas a linha e a importacao_chave
    // permanecem — reimportar o CSV não a ressuscita. Status derivado, ação manual.
    arquivadaEm: text('arquivada_em'),
    // Importação por CSV (nullable = compra manual):
    origem: text('origem'), // ex.: 'nubank'
    tituloOriginal: text('titulo_original'), // texto imutável do extrato (o vínculo)
    // Chave de deduplicação: origem|titulo_original|valor|data. Única — reimportar não duplica.
    // NULLs são distintos no SQLite, então compras manuais não colidem.
    importacaoChave: text('importacao_chave'),
  },
  t => [uniqueIndex('compra_importacao_chave_unico').on(t.importacaoChave)],
)

export const parcela = sqliteTable('parcela', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  compraId: integer('compra_id')
    .notNull()
    .references(() => compra.id, { onDelete: 'cascade' }),
  // Sem cascade no fatura_id: excluir compra esvazia a fatura, que permanece.
  faturaId: integer('fatura_id')
    .notNull()
    .references(() => fatura.id),
  numero: integer('numero').notNull(), // 1..num_parcelas
  valorCentavos: integer('valor_centavos').notNull(),
})

// Pessoas com quem se divide uma despesa (cadastro reutilizável).
export const pessoa = sqliteTable('pessoa', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  // nome único: cadastro limpo e find-or-create idempotente (como categoria).
  nome: text('nome').notNull().unique(),
  criadoEm: text('criado_em')
    .notNull()
    .default(sql`CURRENT_TIMESTAMP`),
})

// Divisão de uma linha da fatura (parcela) com uma pessoa: o que ela deve.
// É um "a receber" — não altera o total da fatura nem o limite do cartão.
// A sua parte é o resto: valor da parcela − soma das divisões.
export const divisao = sqliteTable(
  'divisao',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    // Segue a parcela: excluir a compra (cascade na parcela) remove as divisões.
    parcelaId: integer('parcela_id')
      .notNull()
      .references(() => parcela.id, { onDelete: 'cascade' }),
    pessoaId: integer('pessoa_id')
      .notNull()
      .references(() => pessoa.id),
    valorCentavos: integer('valor_centavos').notNull(), // > 0 (validado na API)
    // recebido_em null = em aberto; preenchido = quitado. Status derivado; única ação manual.
    recebidoEm: text('recebido_em'),
    criadoEm: text('criado_em')
      .notNull()
      .default(sql`CURRENT_TIMESTAMP`),
  },
  // Cada pessoa aparece uma vez por linha: edita-se o valor em vez de duplicar.
  t => [uniqueIndex('divisao_parcela_pessoa_unico').on(t.parcelaId, t.pessoaId)],
)

// Contas fixas da casa: um "template" recorrente (aluguel, luz, internet…).
// Gera uma ocorrência por mês (conta_mensal); o valor pode mudar de um mês para o outro.
export const contaFixa = sqliteTable('conta_fixa', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  // descrição única: é o vínculo/dedup da importação por CSV e find-or-create idempotente.
  descricao: text('descricao').notNull().unique(),
  valorPadraoCentavos: integer('valor_padrao_centavos').notNull(), // palpite inicial do mês
  diaVencimento: integer('dia_vencimento').notNull(), // 1–31 (validado na API)
  categoriaId: integer('categoria_id').references(() => categoria.id), // opcional
  // null = ativa; preenchida (YYYY-MM-DD) = arquivada/pausada. Status derivado, ação manual.
  arquivadaEm: text('arquivada_em'),
  criadoEm: text('criado_em')
    .notNull()
    .default(sql`CURRENT_TIMESTAMP`),
})

// Ocorrência de uma conta fixa num mês. Faz o papel da `parcela` na fatura: é a
// linha que aparece no mês e que pode ser dividida (numa fase seguinte).
export const contaMensal = sqliteTable(
  'conta_mensal',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    contaFixaId: integer('conta_fixa_id')
      .notNull()
      .references(() => contaFixa.id, { onDelete: 'cascade' }),
    mesReferencia: text('mes_referencia').notNull(), // YYYY-MM
    valorCentavos: integer('valor_centavos').notNull(), // começa = valor_padrao; editável no mês
    dataVencimento: text('data_vencimento').notNull(), // YYYY-MM-DD (dia dentro do mês, com clamp)
    pagaEm: text('paga_em'), // null = única ação manual
  },
  // Uma ocorrência por conta por mês: find-or-create não duplica.
  t => [uniqueIndex('conta_mensal_conta_mes_unico').on(t.contaFixaId, t.mesReferencia)],
)

// Divisão de uma conta do mês entre pessoas — o "a receber" da conta, igual ao da
// fatura (tabela `divisao`), mas ligado à `conta_mensal`. A divisão persiste de um
// mês para o outro: ao materializar um mês novo, as partes são copiadas e reescaladas
// na mesma proporção para o novo valor (ver server/utils/divisaoConta.ts).
export const divisaoConta = sqliteTable(
  'divisao_conta',
  {
    id: integer('id').primaryKey({ autoIncrement: true }),
    // Segue a ocorrência: excluir a conta_mensal (cascade) remove as divisões.
    contaMensalId: integer('conta_mensal_id')
      .notNull()
      .references(() => contaMensal.id, { onDelete: 'cascade' }),
    pessoaId: integer('pessoa_id')
      .notNull()
      .references(() => pessoa.id),
    valorCentavos: integer('valor_centavos').notNull(), // > 0 (validado na API)
    // recebido_em null = em aberto; preenchido = quitado. Status derivado, ação manual.
    recebidoEm: text('recebido_em'),
    criadoEm: text('criado_em')
      .notNull()
      .default(sql`CURRENT_TIMESTAMP`),
  },
  // Cada pessoa aparece uma vez por ocorrência: edita-se o valor em vez de duplicar.
  t => [uniqueIndex('divisao_conta_conta_pessoa_unico').on(t.contaMensalId, t.pessoaId)],
)

// Tipos inferidos para uso nas APIs (server/api/) das próximas fases.
export type Categoria = typeof categoria.$inferSelect
export type NovaCategoria = typeof categoria.$inferInsert
export type Cartao = typeof cartao.$inferSelect
export type NovoCartao = typeof cartao.$inferInsert
export type Fatura = typeof fatura.$inferSelect
export type NovaFatura = typeof fatura.$inferInsert
export type Compra = typeof compra.$inferSelect
export type NovaCompra = typeof compra.$inferInsert
export type Parcela = typeof parcela.$inferSelect
export type NovaParcela = typeof parcela.$inferInsert
export type Pessoa = typeof pessoa.$inferSelect
export type NovaPessoa = typeof pessoa.$inferInsert
export type Divisao = typeof divisao.$inferSelect
export type NovaDivisao = typeof divisao.$inferInsert
export type ContaFixa = typeof contaFixa.$inferSelect
export type NovaContaFixa = typeof contaFixa.$inferInsert
export type ContaMensal = typeof contaMensal.$inferSelect
export type NovaContaMensal = typeof contaMensal.$inferInsert
export type DivisaoConta = typeof divisaoConta.$inferSelect
export type NovaDivisaoConta = typeof divisaoConta.$inferInsert
