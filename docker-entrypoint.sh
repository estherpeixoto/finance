#!/bin/sh
# Sobe o servidor Nitro (só frontend). O backend é a API em Rust; este servidor
# repassa /api via API_PROXY_TARGET. Não há banco local.
set -e

echo "→ Iniciando servidor em ${NITRO_HOST:-0.0.0.0}:${NITRO_PORT:-3000}"
exec node .output/server/index.mjs
