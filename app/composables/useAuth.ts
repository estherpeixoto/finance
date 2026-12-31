// Autenticação por sessão: login/logout e o usuário logado. Login e logout fazem um
// reload de verdade (window.location), zerando o estado do Nuxt e o `cartaoSelecionado`
// — assim nenhum resquício de um usuário aparece para o outro ao trocar de conta.
export interface Usuario {
  id: number
  nome: string
  email: string
  // `true` enquanto a senha é provisória (primeiro login): manda para /trocar-senha.
  trocarSenha: boolean
}

export function useAuth() {
  const usuario = useState<Usuario | null>('usuario', () => null)

  function limparEstadoLocal() {
    if (!import.meta.client) return
    try {
      localStorage.removeItem('cartaoSelecionado')
    }
    catch {
      // localStorage pode estar indisponível — ignora.
    }
  }

  // Entra; em caso de credencial errada, o $fetch lança (422) e a tela mostra o erro.
  async function entrar(email: string, password: string) {
    const u = await $fetch<Usuario>('/api/login', {
      method: 'POST',
      body: { email, password },
    })
    usuario.value = u
    limparEstadoLocal()
    // Senha provisória → tela de troca; senão, home.
    if (import.meta.client) location.href = u.trocarSenha ? '/trocar-senha' : '/'
    return u
  }

  // Define a senha própria no primeiro login (senha provisória). `confirmacao` vai como
  // `password_confirmation` (nome que a regra `confirmed` espera).
  async function definirSenha(senha: string, confirmacao: string) {
    const u = await $fetch<Usuario>('/api/senha', {
      method: 'PUT',
      body: { password: senha, password_confirmation: confirmacao },
    })
    usuario.value = u
    return u
  }

  async function sair() {
    try {
      await $fetch('/api/logout', { method: 'POST' })
    }
    catch {
      // Mesmo se o logout falhar (sessão já expirada), limpamos e saímos.
    }
    usuario.value = null
    limparEstadoLocal()
    if (import.meta.client) location.href = '/login'
  }

  // Pede o e-mail de redefinição. A API responde igual exista ou não a conta.
  async function esqueciSenha(email: string) {
    await $fetch('/api/esqueci-senha', { method: 'POST', body: { email } })
  }

  // Redefine a senha com o token do link. `confirmacao` vai como `password_confirmation`
  // (nome que a regra `confirmed` espera).
  async function redefinirSenha(dados: {
    token: string
    email: string
    senha: string
    confirmacao: string
  }) {
    await $fetch('/api/redefinir-senha', {
      method: 'POST',
      body: {
        token: dados.token,
        email: dados.email,
        password: dados.senha,
        password_confirmation: dados.confirmacao,
      },
    })
  }

  return { usuario, entrar, sair, definirSenha, esqueciSenha, redefinirSenha }
}
