# Minhas Finanças

App web/mobile (PWA) pessoal para gerenciar faturas de cartão de crédito. Uso individual, sem multiusuário.

## Stack

- Nuxt (última versão estável) + Vue 3 + TypeScript
- Rotas de servidor com Nitro (`server/api/`) — hoje é o backend que roda
- SQLite + Drizzle ORM (migrations versionadas em `server/db/migrations/`)
- Vitest para testes
- PWA via `@vite-pwa/nuxt`
- **Em migração (só dev por enquanto):** toda a lógica foi portada para uma API em Laravel Rust (`api/`) sobre PostgreSQL, com o Nuxt virando só frontend. O contrato (`/api/**`, JSON camelCase, status) é preservado. Fases R* em `docs/plano.md` (R0–R9 concluídas em dev); decisões em `docs/decisoes.md`. No `compose.dev.yaml` o Nitro **repassa `/api` para a API Rust** via `server/middleware/api-proxy.ts` quando `API_PROXY_TARGET` está setado; sem a variável (e em produção) o Nitro/SQLite segue servindo `/api`. k3s/produção ficam para depois.

## Comandos

- `pnpm dev`: servidor local (http://localhost:3000)
- `pnpm build` / `pnpm preview`: build de produção e preview local
- `pnpm test`: testes (Vitest); `pnpm test:watch` para modo interativo
- `pnpm lint`: lint (ESLint via `@nuxt/eslint`)
- `pnpm db:generate` / `pnpm db:migrate`: migrations do Drizzle

## Regras de domínio (não quebrar)

- **Dinheiro é inteiro em centavos.** Nunca use float. Formate só na UI.
- **O lançamento pertence a uma fatura (`fatura_id`).** A fatura nunca é calculada a partir da data da compra. A data da compra é opcional e só informativa.
- **A fatura aberta de um cartão** é a fatura com a menor `data_fechamento >= hoje`. Se ela não existir, crie na hora. Essa regra vive numa única função (`faturaAberta`), coberta por testes.
- **O status da fatura é derivado, não gravado:** `aberta` / `fechada` vêm das datas, `paga` vem de `paga_em` preenchido. O pagamento é a única ação manual.
- **Parcelas são registros próprios.** A parcela 1 vai na fatura escolhida e as demais nas faturas seguintes do mesmo cartão, criadas se preciso.
- **Datas sem hora** (`YYYY-MM-DD`), comparadas no fuso `America/Sao_Paulo`.

Detalhes em `docs/modelo-dados.md`.

## Como trabalhar neste projeto

- Simples primeiro. Sem abstrações antecipadas, sem camadas "para o futuro".
- Não adicionar dependência nova sem perguntar.
- Uma fase de `docs/plano.md` por vez. Ao terminar, marque o checkbox.
- Regra de domínio nova ou alterada: atualize `docs/modelo-dados.md` no mesmo commit.
- Decisão de arquitetura: registre uma linha em `docs/decisoes.md`.
- Escopo: consulte `docs/mvp.md` antes de implementar algo que não está no plano.

## Referências

- Escopo do MVP: `docs/mvp.md`
- Modelo de dados e regras: `docs/modelo-dados.md`
- Plano de implementação: `docs/plano.md`
- Decisões: `docs/decisoes.md`
- Telas (Claude Design): https://claude.ai/artifact/6RMiLL3KQ2fLn9HwS2vN7W
