// Virada da migração (R8): quando API_PROXY_TARGET está definido, o Nitro para de
// servir /api com o código TS/SQLite e repassa tudo para a API em Rust (Postgres).
// Sem a variável, os handlers em server/api/** continuam respondendo (SQLite).
//
// É um middleware (roda ANTES dos handlers de rota), então o proxy sempre vence os
// handlers de server/api/**. Vale em dev e em produção; o padrão é desligado.
export default defineEventHandler(async (event) => {
  const target = process.env.API_PROXY_TARGET
  if (!target) return

  const url = getRequestURL(event)
  if (url.pathname !== '/api' && !url.pathname.startsWith('/api/')) return

  // Repassa caminho + query; o grupo `api` do Laravel Rust já tem o prefixo /api.
  return proxyRequest(event, `${target}${url.pathname}${url.search}`)
})
