# Imagem do frontend (Nuxt + Nitro). Serve só a UI/PWA e repassa /api para a
# API em Rust (via API_PROXY_TARGET). Não há banco local.
FROM node:22-bookworm

# pnpm via corepack (lockfile v9 -> pnpm 9)
ENV PNPM_HOME=/pnpm
ENV PATH=$PNPM_HOME:$PATH
RUN corepack enable && corepack prepare pnpm@9 --activate

WORKDIR /app

# O postinstall roda `nuxt prepare`, então o código precisa estar presente
# antes do install. O .containerignore evita copiar node_modules/.output.
COPY . .

RUN pnpm install --frozen-lockfile
RUN pnpm build

ENV NODE_ENV=production
ENV NITRO_HOST=0.0.0.0
ENV NITRO_PORT=3000
# Alvo da API em Rust; defina no deploy (ex. http://api:8000).
# ENV API_PROXY_TARGET=

EXPOSE 3000

# Runtime sem privilégio: o usuário `node` (uid 1000) já existe na imagem base e
# serve o .output (só leitura; o Nitro não grava em disco em produção).
USER node

ENTRYPOINT ["./docker-entrypoint.sh"]
