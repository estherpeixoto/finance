// A API é a aplicação em Laravel Rust (Postgres). O Nitro do Nuxt é só frontend e
// não tem backend próprio: este middleware (roda ANTES de qualquer handler) repassa
// todo /api para a API em Rust. Não há mais código TS/SQLite servindo /api.
//
// Alvo via API_PROXY_TARGET (no compose: http://api:8000); sem a variável, assume
// http://127.0.0.1:8000 (API rodando localmente).
export default defineEventHandler(async (event) => {
  const url = getRequestURL(event)
  if (url.pathname !== '/api' && !url.pathname.startsWith('/api/')) return

  const target = process.env.API_PROXY_TARGET || 'http://127.0.0.1:8000'
  // Repassa caminho + query; o grupo `api` do Laravel Rust já tem o prefixo /api.
  // `accept: application/json` força o contrato JSON: sem ele, o guest cairia num
  // redirect do `Authenticate`/`attempt` (em vez de 401/422 JSON) e o front leria
  // como sucesso. O h3 mescla este header sobre os repassados (cookie/Sec-Fetch-* seguem).
  return proxyRequest(event, `${target}${url.pathname}${url.search}`, {
    headers: { accept: 'application/json' },
  })
})
