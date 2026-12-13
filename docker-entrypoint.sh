#!/bin/sh
# Ao subir o container: garante a pasta do banco, aplica migrations, roda o
# seed (idempotente) e sobe o servidor Nitro. O banco persiste no volume.
set -e

DB_PATH="${DATABASE_PATH:-/app/.data/app.sqlite}"
mkdir -p "$(dirname "$DB_PATH")"

echo "→ Aplicando migrations (drizzle) em $DB_PATH"
pnpm db:migrate

echo "→ Seed de categorias"
pnpm db:seed

echo "→ Iniciando servidor em ${NITRO_HOST:-0.0.0.0}:${NITRO_PORT:-3000}"
exec node .output/server/index.mjs
