# Plano de implementação

Uma fase por sessão. Comece em plan mode e marque o checkbox ao concluir.

## Fase 1 — Setup
- [x] Projeto Nuxt + TypeScript
- [x] Drizzle + SQLite, scripts `db:generate` / `db:migrate`
- [x] Vitest configurado
- [x] Lint
- [x] Atualizar a seção "Comandos" do `CLAUDE.md`

## Fase 2 — Schema
- [ ] Tabelas de `docs/modelo-dados.md`
- [ ] Seed de categorias
- [ ] Utilitário de dinheiro: `formatarBRL(centavos)` e `parseBRL(texto)` com testes

## Fase 3 — Regras de fatura (testes primeiro)
- [ ] Funções puras de data: próxima ocorrência de um dia do mês, último dia do mês
- [ ] `statusFatura(fatura, hoje)`
- [ ] `faturaAberta(cartaoId, hoje)`
- [ ] `proximaFatura(fatura)`
- [ ] Casos de teste: hoje = dia do fechamento, virada de ano, dia 31, fevereiro

## Fase 4 — Cartões
- [ ] API: listar, criar, editar
- [ ] Tela Cartões (lista + formulário)

## Fase 5 — Lançamentos
- [ ] `criarCompra` com divisão das parcelas (resto na parcela 1), em transação
- [ ] API: criar, editar, excluir compra
- [ ] Tela Novo lançamento (foco no valor, fatura aberta pré-selecionada, data em "Mais opções")

## Fase 6 — Faturas
- [ ] API: faturas por cartão, detalhe com parcelas, marcar/desmarcar paga, editar datas
- [ ] Tela Detalhe da fatura (abas por mês)

## Fase 7 — Tela inicial
- [ ] Seletor de cartão (lembrar o último usado)
- [ ] Card da fatura aberta, limite disponível, próximas 3 faturas, últimos lançamentos
- [ ] Botão "+"

## Fase 8 — PWA e deploy
- [ ] `@vite-pwa/nuxt`, manifest, ícones
- [ ] Revisão a 390px
- [ ] Deploy (instância própria, protegida no proxy/acesso)
