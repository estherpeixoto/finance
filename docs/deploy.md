# Deploy

> **Caminho principal hoje:** Kubernetes (k3s) no repo de infra `svr01` — build no
> GitHub Actions (`.github/workflows/build.yml`), imagem no GHCR, manifests em
> `apps/finance/` do `svr01`. Lá o app fica **exposto público sem proteção na borda**
> (decisão de 2026-12-24 em `docs/decisoes.md`), diferente do que a seção 4 abaixo sugere.
> As instruções abaixo são o caminho alternativo bare-host (systemd + proxy).

App pessoal, uso individual, **sem login**. A proteção de acesso fica na camada de
infraestrutura (proxy reverso + HTTPS). O build é um servidor Node (Nitro) com SQLite em
arquivo.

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
