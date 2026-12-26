#!/bin/sh
# Entrypoint de desenvolvimento: instala deps no volume se preciso e sobe o
# `nuxt dev` com hot reload. O Nitro é só frontend; o backend é a API em Rust
# (serviço `api`), para quem este container repassa /api via API_PROXY_TARGET.
set -e

# O volume node_modules começa vazio no primeiro `up`; instala e persiste nele.
if [ ! -d node_modules/nuxt ]; then
  echo "→ Instalando dependências (node_modules do volume está vazio)"
  # store fora de /app: /app é bind mount do host e não deve receber o store do pnpm
  pnpm install --frozen-lockfile --store-dir /pnpm/store
fi

echo "→ nuxt dev em ${NITRO_HOST:-0.0.0.0}:${NITRO_PORT:-3000}"
exec pnpm dev --host "${NITRO_HOST:-0.0.0.0}" --port "${NITRO_PORT:-3000}"
