# Deploy

> **Caminho principal hoje:** Kubernetes (k3s) no repo de infra `svr01` — build no
> GitHub Actions (`.github/workflows/build.yml`), imagem no GHCR, manifests em
> `apps/finance/` do `svr01`. **Atualização (2026-12-28):** o app passou a ter **login e
> multiusuário** (ver `docs/decisoes.md`), revertendo o "exposto público sem proteção na
> borda" de 2026-12-24 — a proteção agora é o próprio login, não um basic auth na borda.
> As instruções abaixo (bare-host, SQLite, "sem login") são do caminho antigo e estão
> desatualizadas nesse ponto.
>
> **Esqueci-senha (Fase A2):** em QA/produção o Secret `finance-secrets` (repo `svr01`, um por
> namespace) precisa de `MAIL_MAILER=resend`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS` num domínio
> **verificado** no Resend, `MAIL_FROM_NAME="Minhas Finanças"` (senão o e-mail sai como
> "Laravel", default de `APP_NAME`), e `FRONT_URL` do ambiente — **QA:**
> `https://qa.financas.ritualcore.com.br`, **prod:** `https://financas.ritualcore.com.br`
> (o link do reset aponta pra essa URL; copiar a de prod no ns `qa` mandaria o link pro lugar
> errado). Enquanto ficar no `MAIL_MAILER=log` (default), os links de redefinição — válidos — são
> **escritos no log** em vez de enviados. Os tokens vivem no cache `database` (já in-cluster).
> Obs.: o remetente de teste `onboarding@resend.dev` só entrega para o e-mail da própria conta
> Resend; para enviar a outros usuários é preciso o domínio verificado.
>
> **Primeiro acesso:** QA e produção sobem **sem nenhuma conta** (o seeder só cria o admin em
> `local`/`testing`). Ninguém loga até rodar, no pod da API, **`api usuario:criar <email> --nome
> "..." --admin`** — o entrypoint da imagem é `api` (não `laravel`), e `--admin` dá acesso à
> rotina de cadastro de usuários (`/usuarios`), pela qual essa conta cria as demais. Use `api
> dados:adotar <email>` se os dados já estiverem naquele banco. O deploy k3s roda o `migrate`
> (+`--seed`, só as categorias em prod) sozinho pelo initContainer; o `compose` de dev **não**
> aplica migrations — ver `plano.md`.

App pessoal; **desde 2026-12-28 tem login/multiusuário** (as menções a "sem login" abaixo são
do caminho antigo). O build atual é a API Rust/Postgres + o front Nuxt (ver as fases K* e A em
`docs/plano.md`); a descrição Node/SQLite abaixo é histórica.

## Pré-requisitos na máquina de produção

- Node 22+ e `pnpm`.
- Um diretório persistente para o banco (ex.: `/var/lib/minhas-financas/`).
- Um proxy reverso (nginx ou Caddy) com HTTPS.

## Passo a passo

### 1. Build

```bash
pnpm install
pnpm build          # gera .output/
```

### 2. Banco de dados

Defina `DATABASE_PATH` para um caminho persistente (fora de `.output/`, que é recriado a
cada build) e aplique as migrations **uma vez** (e a cada deploy que traga migration nova):

```bash
export DATABASE_PATH=/var/lib/minhas-financas/app.sqlite
pnpm db:migrate     # cria/atualiza as tabelas
pnpm db:seed        # opcional: popula as categorias padrão (idempotente)
```

As migrations versionadas ficam em `server/db/migrations/`. Não há auto-migração em runtime
(decisão de simplicidade): rode `pnpm db:migrate` no deploy.

### 3. Subir o servidor

```bash
export DATABASE_PATH=/var/lib/minhas-financas/app.sqlite
export PORT=3000
node .output/server/index.mjs
```

Mantenha o processo vivo com **systemd** ou **PM2**. Exemplo de unit systemd:

```ini
[Unit]
Description=Minhas Financas
After=network.target

[Service]
WorkingDirectory=/opt/minhas-financas
Environment=DATABASE_PATH=/var/lib/minhas-financas/app.sqlite
Environment=PORT=3000
ExecStart=/usr/bin/node .output/server/index.mjs
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

### 4. Proteger o acesso

Como não há login, proteja no proxy. Exemplo com **Caddy** (Basic Auth + HTTPS automático):

```
financas.seudominio.com {
    basic_auth {
        esther <hash-bcrypt>   # gere com: caddy hash-password
    }
    reverse_proxy localhost:3000
}
```

Alternativas: allowlist de IP, VPN/Tailscale, ou OAuth no proxy. Use sempre HTTPS.

### 5. Backup

O estado todo vive no arquivo SQLite (`DATABASE_PATH`). Faça backup periódico dele (com o
servidor parado, ou via `sqlite3 ... ".backup"`). Inclua os arquivos `-wal`/`-shm` se
existirem no momento da cópia.

## PWA

O app é instalável (manifest + service worker). Em produção, com HTTPS, o navegador oferece
"Adicionar à tela de início". Offline de dados está fora do MVP: o service worker só faz
cache dos assets estáticos.
