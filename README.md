# Minhas Finanças

App web/mobile (PWA) pessoal para gerenciar faturas de cartão de crédito. Uso
individual, sem multiusuário.

Duas peças:

- **Frontend** — Nuxt + Vue 3 (este repositório, na raiz). Só UI/PWA. O Nitro não
  tem backend próprio: o middleware `server/middleware/api-proxy.ts` repassa todo
  `/api/**` para a API (via `API_PROXY_TARGET`).
- **Backend** — API em Laravel Rust em [`api/`](api/), sobre PostgreSQL. Toda a
  lógica de domínio e os endpoints `/api/**` (JSON camelCase).

Escopo, modelo de dados, plano e decisões em [`docs/`](docs/).

## Desenvolvimento (compose)

Sobe frontend + API + Postgres com hot reload:

```bash
podman-compose -f compose.dev.yaml up -d --build
podman-compose -f compose.dev.yaml logs -f
podman-compose -f compose.dev.yaml down
```

App em http://localhost:3000. O `/api` é repassado para a API em Rust
(`api:8000`), que fala com o Postgres (`api_dev`). O primeiro `up` instala as
dependências do front no volume (mais lento uma vez).

Comandos do front: `pnpm dev` / `pnpm build` / `pnpm preview` / `pnpm test`
(Vitest, só front) / `pnpm lint`. Backend em `api/`: `cargo test`, `cargo run`
(ver [`api/AGENTS.md`](api/AGENTS.md)).

## Imagens (produção)

Duas imagens no GHCR, buildadas pelo GitHub Actions
([`.github/workflows/build.yml`](.github/workflows/build.yml)):

- `ghcr.io/estherpeixoto/finance` — frontend (`Containerfile`).
- `ghcr.io/estherpeixoto/finance-api` — API em Rust (`api/Containerfile`).

O cluster k3s só puxa as imagens; os manifests e o deploy ficam no repositório de
infra `svr01`. O Postgres roda **dentro do cluster** (app `finance-postgres`, com PVC e backup
diário), uma instância por namespace (ver as fases K* em [`docs/plano.md`](docs/plano.md)).

Build local de uma imagem (ex.: frontend):

```bash
podman build -t minhas-financas -f Containerfile .
```
