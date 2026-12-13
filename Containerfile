# Imagem única para o app pessoal (Nuxt + Nitro + SQLite via better-sqlite3).
# Mantém as devDependencies para que `pnpm build`, `pnpm db:migrate` e
# `pnpm db:seed` rodem dentro do container, igual ao fluxo de desenvolvimento.
FROM node:22-bookworm

# pnpm via corepack (lockfile v9 -> pnpm 9)
ENV PNPM_HOME=/pnpm
ENV PATH=$PNPM_HOME:$PATH
RUN corepack enable && corepack prepare pnpm@9 --activate

WORKDIR /app

# O postinstall roda `nuxt prepare`, então o código precisa estar presente
# antes do install. O .containerignore evita copiar node_modules/.output/.data.
COPY . .

# Compila o better-sqlite3 (toolchain nativo já vem na imagem bookworm) e builda.
RUN pnpm install --frozen-lockfile
RUN pnpm build

# A partir daqui é produção. O banco vive num volume em /app/.data.
ENV NODE_ENV=production
ENV DATABASE_PATH=/app/.data/app.sqlite
ENV NITRO_HOST=0.0.0.0
ENV NITRO_PORT=3000

EXPOSE 3000
VOLUME ["/app/.data"]

ENTRYPOINT ["./docker-entrypoint.sh"]
