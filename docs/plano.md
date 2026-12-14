# Plano de implementação

Uma fase por sessão. Comece em plan mode e marque o checkbox ao concluir.

## Fase 1 — Setup
- [x] Projeto Nuxt + TypeScript
- [x] Drizzle + SQLite, scripts `db:generate` / `db:migrate`
- [x] Vitest configurado
- [x] Lint
- [x] Atualizar a seção "Comandos" do `CLAUDE.md`

## Fase 2 — Schema
- [x] Tabelas de `docs/modelo-dados.md`
- [x] Seed de categorias
- [x] Utilitário de dinheiro: `formatarBRL(centavos)` e `parseBRL(texto)` com testes

## Fase 3 — Regras de fatura (testes primeiro)
- [x] Funções puras de data: próxima ocorrência de um dia do mês, último dia do mês
- [x] `statusFatura(fatura, hoje)`
- [x] `faturaAberta(cartaoId, hoje)`
- [x] `proximaFatura(fatura)`
- [x] Casos de teste: hoje = dia do fechamento, virada de ano, dia 31, fevereiro

## Fase 4 — Cartões
- [x] API: listar, criar, editar
- [x] Tela Cartões (lista + formulário)

## Fase 5 — Lançamentos
- [x] `criarCompra` com divisão das parcelas (resto na parcela 1), em transação
- [x] API: criar, editar, excluir compra
- [x] Tela Novo lançamento (foco no valor, fatura aberta pré-selecionada, data em "Mais opções")

## Fase 6 — Faturas
- [x] API: faturas por cartão, detalhe com parcelas, marcar/desmarcar paga, editar datas
- [x] Tela Detalhe da fatura (abas por mês)

## Fase 7 — Tela inicial
- [x] Seletor de cartão (lembrar o último usado)
- [x] Card da fatura aberta, limite disponível, próximas 3 faturas, últimos lançamentos
- [x] Botão "+"

## Fase 8 — PWA e deploy
- [x] `@vite-pwa/nuxt`, manifest, ícones
- [x] Revisão a 390px
- [x] Deploy (instância própria, protegida no proxy/acesso) — documentado em `docs/deploy.md`

---

# v2

## Fase 9 — Importação de fatura por CSV (Nubank)
- [x] Campos de import na `compra` (`origem`, `titulo_original`, `importacao_chave` UNIQUE) + migration
- [x] Parser por banco em `server/utils/importadores/` (Nubank; extensível) + testes
- [x] `importarLancamentos` idempotente (dedup por `importacao_chave`) + testes
- [x] API: `POST /api/importacoes`, `GET /api/importadores`, `PUT /api/compras/[id]/nome`
- [x] Tela `importar.vue` + editar nome "fantasia" na fatura (mantendo o vínculo original)

## Fase 10 — Divisão de despesas (quem me deve)
- [x] Tabelas `pessoa` e `divisao` (único parcela+pessoa) + migration `0002`
- [x] `ratear` + validação + lógica `divisao.ts` (criar/editar/remover, recebido, dividir igual, totais) + testes
- [x] API: pessoas (lista/cadastro/resumo), divisões por parcela (get/post/igual), `divisoes/[id]` (put/delete/recebimento)
- [x] `lancamentosDaFatura` devolve `aReceberCentavos`/`divididoCentavos` por linha
- [x] Telas: `/lancamentos/[parcelaId]/dividir`, `/pessoas`, selo + botão dividir na fatura
- [x] Divisão sobrevive à reimportação do CSV (teste)

## Fase 11 — Arquivar lançamento (soft delete)
- [x] Coluna `compra.arquivada_em` (nullable) + migration `0003`
- [x] `arquivarCompra` + excluir arquivadas de `totalFatura`, `limiteDisponivel`, `lancamentosDaFatura`, `ultimosLancamentos`, `totaisPorPessoa`; nova `lancamentosArquivadosDaFatura`
- [x] API: `PUT /api/compras/[id]/arquivamento`; detalhe da fatura devolve `lancamentosArquivados`
- [x] Tela: ação arquivar por linha + seção "Arquivados" (recolhível, com desarquivar)
- [x] Arquivado não ressuscita na reimportação do CSV (teste) + caso do estorno negativo

## Fase 12 — Importação do Itaú (planilha xlsx)
- [x] `fflate` para descompactar o xlsx; tipos compartilhados em `importadores/tipos.ts`
- [x] Parser `itau.ts` (puro/testável): sharedStrings + sheet, data-serial do Excel, coluna de
  parcela, valor decimal em centavos, vencimento detectado da planilha + fixture + testes
- [x] Registro com `binario: true`; `/api/importadores` expõe `binario`; a API resolve o
  vencimento (corpo ou detectado) e devolve o usado
- [x] Tela: lê base64 para bancos binários, vencimento opcional no Itaú, mostra o vencimento
