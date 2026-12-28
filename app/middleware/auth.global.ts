// Guard global: tudo exige sessão, menos as telas públicas de auth. Checa `/api/me`.
// Usa `useRequestFetch()` para, no SSR, repassar o cookie da requisição (senão todo F5
// numa rota protegida mandaria a pessoa logada para o /login). Guest → 401 → /login.
// 5xx/erro de rede NÃO é guest: deixa passar e a página lida com o erro.
const PUBLICAS = ['/login', '/esqueci-senha', '/redefinir-senha']

export default defineNuxtRouteMiddleware(async (to) => {
  if (PUBLICAS.includes(to.path)) return

  const pedir = useRequestFetch()
  try {
    await pedir('/api/me')
  }
  catch (e) {
    const status = (e as { response?: { status?: number }, statusCode?: number })?.response?.status
      ?? (e as { statusCode?: number })?.statusCode
    if (status === 401) return navigateTo('/login')
    // Outros erros: não redireciona (não trata como deslogado).
  }
})
