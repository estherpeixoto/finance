// Guard global: tudo exige sessão, menos as telas públicas de auth. Checa `/api/me`.
// Usa `useRequestFetch()` para, no SSR, repassar o cookie da requisição (senão todo F5
// numa rota protegida mandaria a pessoa logada para o /login). Guest → 401 → /login.
// 5xx/erro de rede NÃO é guest: deixa passar e a página lida com o erro.
const PUBLICAS = ['/login', '/esqueci-senha', '/redefinir-senha']

export default defineNuxtRouteMiddleware(async (to) => {
  if (PUBLICAS.includes(to.path)) return

  const { usuario } = useAuth()
  const pedir = useRequestFetch()
  try {
    // Guarda o usuário no estado (o layout usa p/ o menu de admin; a tela de troca, p/ o e-mail).
    const me = await pedir<typeof usuario.value>('/api/me')
    usuario.value = me
    // Senha provisória: só a tela de troca é liberada até definir uma senha própria.
    if (me?.trocarSenha && to.path !== '/trocar-senha') return navigateTo('/trocar-senha')
    if (!me?.trocarSenha && to.path === '/trocar-senha') return navigateTo('/')
    // Rotina de usuários: restrita a admin.
    if (to.path.startsWith('/usuarios') && !me?.admin) return navigateTo('/')
  }
  catch (e) {
    const status = (e as { response?: { status?: number }, statusCode?: number })?.response?.status
      ?? (e as { statusCode?: number })?.statusCode
    if (status === 401) return navigateTo('/login')
    // Outros erros: não redireciona (não trata como deslogado).
  }
})
