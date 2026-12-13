#!/bin/sh
# Entrypoint de desenvolvimento: instala deps no volume se preciso, aplica
# migrations + seed e sobe o `nuxt dev` com hot reload.
set -e

DB_PATH="${DATABASE_PATH:-/app/.data/app.sqlite}"
mkdir -p "$(dirname "$DB_PATH")"

# O volume node_modules começa vazio no primeiro `up`; instala (compila o
# better-sqlite3 nativo aqui dentro). Depois persiste no volume.
if [ ! -d node_modules/nuxt ]; then
  echo "→ Instalando dependências (node_modules do volume está vazio)"
  # store fora de /app: /app é bind mount do host e não deve receber o store do pnpm
  pnpm install --frozen-lockfile --store-dir /pnpm/store
fi

echo "→ Aplicando migrations (drizzle) em $DB_PATH"
pnpm db:migrate

echo "→ Seed de categorias"
pnpm db:seed

echo "→ nuxt dev em ${NITRO_HOST:-0.0.0.0}:${NITRO_PORT:-3000}"
exec pnpm dev --host "${NITRO_HOST:-0.0.0.0}" --port "${NITRO_PORT:-3000}"
