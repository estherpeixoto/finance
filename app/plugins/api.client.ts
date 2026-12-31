// SÓ no cliente: envolve o `$fetch` global para tratar 401 (sessão expirada no meio do
// uso) → limpa o estado local e manda pro /login. No cliente o processo é de um único
// usuário, então reatribuir o global é seguro (no SSR seria compartilhado entre
// requisições concorrentes e vazaria sessão — por isso nada de SSR aqui; o cookie no SSR
// vai por `useRequestFetch()` em cada página, que é escopado por requisição).
//
// `/api/me` e `/api/login` ficam de fora: o guard global e a tela de login cuidam deles.
export default defineNuxtPlugin(() => {
  const envolvido = globalThis.$fetch.create({
    onResponseError({ request, response }) {
      // Senha provisória: o domínio responde 403 `senha_provisoria`. Em vez de deslogar,
      // manda para a tela de troca (só se não estiver nela).
      if (response?.status === 403 && response?._data?.code === 'senha_provisoria') {
        if (!location.pathname.startsWith('/trocar-senha')) location.href = '/trocar-senha'
        return
      }
      if (response?.status !== 401) return
      const url = typeof request === 'string' ? request : (request as Request)?.url ?? ''
      if (url.includes('/api/me') || url.includes('/api/login')) return
      if (location.pathname.startsWith('/login')) return
      try {
        localStorage.removeItem('cartaoSelecionado')
      }
      catch {
        // localStorage pode estar indisponível
      }
      // Reload de verdade: zera todo o estado do Nuxt (nada de um usuário vaza pro outro).
      location.href = '/login'
    },
  })

  globalThis.$fetch = envolvido as typeof globalThis.$fetch
})
