# Nuxt Minimal Starter

Look at the [Nuxt documentation](https://nuxt.com/docs/getting-started/introduction) to learn more.

## Setup

Make sure to install dependencies:

```bash
# npm
npm install

# pnpm
pnpm install

# yarn
yarn install

# bun
bun install
```

## Development Server

Start the development server on `http://localhost:3000`:

```bash
# npm
npm run dev

# pnpm
pnpm dev

# yarn
yarn dev

# bun
bun run dev
```

## Production

Build the application for production:

```bash
# npm
npm run build

# pnpm
pnpm build

# yarn
yarn build

# bun
bun run build
```

Locally preview production build:

```bash
# npm
npm run preview

# pnpm
pnpm preview

# yarn
yarn preview

# bun
bun run preview
```

Check out the [deployment documentation](https://nuxt.com/docs/getting-started/deployment) for more information.

## Podman

A imagem faz o build do Nuxt e, ao subir, aplica as migrations e o seed antes de
iniciar o servidor. O banco SQLite persiste no volume `financas-data` (montado em
`/app/.data`). Variáveis em `.env.example`.

Com `podman-compose` (recomendado):

```bash
podman-compose up -d --build     # build + sobe em background
podman-compose logs -f           # acompanhar a inicialização
podman-compose down              # parar (o volume/banco permanece)
```

Ou direto com `podman`:

```bash
podman build -t minhas-financas -f Containerfile .
podman run -d --name minhas-financas -p 3000:3000 \
  -v financas-data:/app/.data minhas-financas
```

App em http://localhost:3000. Backup do banco = copiar o volume `financas-data`.

### Desenvolvimento no container (hot reload)

Monta o código do host em `/app` e roda `pnpm dev`; salvar um arquivo recarrega.
O `node_modules` fica num volume do container (o `better-sqlite3` é compilado lá
dentro, nunca o do host) e o banco aparece em `./.data` no host.

```bash
podman-compose -f compose.dev.yaml up --build   # 1º boot instala as deps
```

O primeiro `up` instala as dependências dentro do volume (mais lento uma vez);
os próximos são rápidos.

