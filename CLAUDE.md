# Minhas Finanças

App web/mobile (PWA) para gerenciar faturas de cartão de crédito. **Multiusuário com login** (sessão por cookie; cada usuário vê só os seus dados). **Sem cadastro público**: usuários nascem do seeder (dev), do console (`usuario:criar`) ou da rotina restrita de **admin** (`/api/usuarios`, tela `/usuarios`). O 1º login usa senha provisória e obriga a trocá-la. Admin é `users.is_admin` (promoção por `usuario:admin`). Detalhes em `docs/modelo-dados.md`; decisões em `docs/decisoes.md` (2026-12-28, 2026-12-30).

## Stack

- **Frontend — Nuxt + Vue 3 + TypeScript:** só a UI/PWA. O Nitro do Nuxt não tem backend próprio; o middleware `server/middleware/api-proxy.ts` repassa **todo** `/api/**` para a API em Rust (alvo em `API_PROXY_TARGET`, no compose `http://api:8000`). Não há mais fallback TS/SQLite.
- **Backend — API em Laravel Rust (`api/`) sobre PostgreSQL:** toda a lógica de domínio e os 42 endpoints `/api/**` (JSON camelCase, status preservados). Fases R0–R9 em `docs/plano.md`; decisões em `docs/decisoes.md`.
- **Vitest** só para testes de front (ex. `app/utils/dinheiro.ts`); o domínio é testado no `api/` com `cargo test`.
- **PWA** via `@vite-pwa/nuxt`.
- **Escopo atual: só dev, no compose** (`podman-compose -f compose.dev.yaml`). k3s/produção ficam para depois.

## Comandos

- `pnpm dev`: servidor local (http://localhost:3000)
- `pnpm build` / `pnpm preview`: build de produção e preview local
- `pnpm test`: testes de front (Vitest); `pnpm test:watch` para modo interativo
- `pnpm lint`: lint (ESLint via `@nuxt/eslint`)
- Backend (em `api/`): `cargo test` (testes do domínio) e `cargo run` (sobe a API)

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
