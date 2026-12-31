<script setup lang="ts">
// Rotina restrita de usuários (só admin; o guard global barra não-admin). Lista, cadastra,
// edita e ativa/desativa contas. O usuário criado nasce comum e com senha provisória —
// a senha é mostrada em texto para o admin repassar (não há envio de e-mail).
useHead({ title: 'Usuários — Minhas Finanças' })

interface UsuarioAdmin {
  id: number
  nome: string
  email: string
  admin: boolean
  ativo: boolean
  trocarSenha: boolean
}

const { usuario } = useAuth()
const api = useRequestFetch()

const lista = ref<UsuarioAdmin[]>([])
async function carregar() {
  lista.value = await api<UsuarioAdmin[]>('/api/usuarios')
}
await carregar()

function erroDeCampo(e: unknown, campo: 'nome' | 'email' | 'password'): string | null {
  const err = e as { data?: { errors?: Record<string, string[]> } }
  return err.data?.errors?.[campo]?.[0] ?? null
}

// ---- Cadastro ----
const novoNome = ref('')
const novoEmail = ref('')
const novaSenha = ref('')
const criando = ref(false)
const erroCriar = ref<string | null>(null)

async function criar() {
  if (criando.value) return
  erroCriar.value = null
  criando.value = true
  try {
    await $fetch('/api/usuarios', {
      method: 'POST',
      body: { nome: novoNome.value.trim(), email: novoEmail.value.trim(), password: novaSenha.value },
    })
    novoNome.value = ''
    novoEmail.value = ''
    novaSenha.value = ''
    await carregar()
  }
  catch (e) {
    erroCriar.value = erroDeCampo(e, 'email')
      ?? erroDeCampo(e, 'password')
      ?? erroDeCampo(e, 'nome')
      ?? 'Não foi possível cadastrar. Verifique os dados e tente de novo.'
  }
  finally {
    criando.value = false
  }
}

// ---- Edição (inline) ----
const edicaoId = ref<number | null>(null)
const editNome = ref('')
const editEmail = ref('')
const salvandoEdicao = ref(false)
const erroEditar = ref<string | null>(null)

function abrirEdicao(u: UsuarioAdmin) {
  edicaoId.value = u.id
  editNome.value = u.nome
  editEmail.value = u.email
  erroEditar.value = null
}
function cancelarEdicao() {
  edicaoId.value = null
}
async function salvarEdicao(id: number) {
  if (salvandoEdicao.value) return
  erroEditar.value = null
  salvandoEdicao.value = true
  try {
    await $fetch(`/api/usuarios/${id}`, {
      method: 'PUT',
      body: { nome: editNome.value.trim(), email: editEmail.value.trim() },
    })
    edicaoId.value = null
    await carregar()
  }
  catch (e) {
    erroEditar.value = erroDeCampo(e, 'email') ?? erroDeCampo(e, 'nome') ?? 'Não foi possível salvar.'
  }
  finally {
    salvandoEdicao.value = false
  }
}

// ---- Ativação ----
const alterandoId = ref<number | null>(null)
async function alternarAtivacao(u: UsuarioAdmin) {
  alterandoId.value = u.id
  try {
    await $fetch(`/api/usuarios/${u.id}/ativacao`, {
      method: 'PUT',
      body: { ativo: !u.ativo },
    })
    await carregar()
  }
  catch {
    // silencioso: recarrega para refletir o estado real.
    await carregar()
  }
  finally {
    alterandoId.value = null
  }
}
</script>

<template>
  <div class="usuarios">
    <header class="topo">
      <h1>Usuários</h1>
      <p class="legenda">Cadastre e gerencie quem acessa o app. Novos usuários trocam a senha no primeiro acesso.</p>
    </header>

    <form class="cadastro" @submit.prevent="criar">
      <h2>Novo usuário</h2>
      <p v-if="erroCriar" class="erro" role="alert">{{ erroCriar }}</p>
      <div class="linha">
        <div class="campo">
          <label for="nome">Nome</label>
          <input id="nome" v-model="novoNome" class="input" type="text" required maxlength="120">
        </div>
        <div class="campo">
          <label for="email">E-mail</label>
          <input id="email" v-model="novoEmail" class="input" type="email" required autocomplete="off">
        </div>
        <div class="campo">
          <label for="senha">Senha provisória</label>
          <!-- texto visível: o admin precisa repassar a senha (não há e-mail). -->
          <input id="senha" v-model="novaSenha" class="input" type="text" required minlength="8" autocomplete="off">
          <span class="dica">Mínimo de 8 caracteres. O usuário troca no 1º acesso.</span>
        </div>
      </div>
      <button type="submit" class="botao" :disabled="criando">
        {{ criando ? 'Cadastrando…' : 'Cadastrar usuário' }}
      </button>
    </form>

    <ul class="lista">
      <li v-for="u in lista" :key="u.id" class="item" :class="{ inativo: !u.ativo }">
        <template v-if="edicaoId === u.id">
          <form class="edicao" @submit.prevent="salvarEdicao(u.id)">
            <p v-if="erroEditar" class="erro" role="alert">{{ erroEditar }}</p>
            <div class="linha">
              <input v-model="editNome" class="input" type="text" required maxlength="120" aria-label="Nome">
              <input v-model="editEmail" class="input" type="email" required aria-label="E-mail">
            </div>
            <div class="acoes">
              <button type="submit" class="botao botao-sm" :disabled="salvandoEdicao">Salvar</button>
              <button type="button" class="link" @click="cancelarEdicao">Cancelar</button>
            </div>
          </form>
        </template>
        <template v-else>
          <div class="info">
            <div class="nome-linha">
              <strong>{{ u.nome }}</strong>
              <span v-if="u.admin" class="tag tag-admin">admin</span>
              <span v-if="!u.ativo" class="tag tag-inativo">inativo</span>
              <span v-if="u.trocarSenha" class="tag tag-prov">senha provisória</span>
            </div>
            <span class="email">{{ u.email }}</span>
          </div>
          <div class="acoes">
            <button type="button" class="link" @click="abrirEdicao(u)">Editar</button>
            <!-- Não dá para desativar a própria conta. -->
            <button
              v-if="u.id !== usuario?.id"
              type="button"
              class="link"
              :class="{ 'link-perigo': u.ativo }"
              :disabled="alterandoId === u.id"
              @click="alternarAtivacao(u)"
            >
              {{ u.ativo ? 'Desativar' : 'Reativar' }}
            </button>
          </div>
        </template>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.usuarios {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
}
.topo h1 {
  font-size: 22px;
  font-weight: 700;
  margin: 0;
}
.legenda {
  font-size: 14px;
  color: var(--cor-texto-suave);
  margin: 4px 0 0;
}
.cadastro {
  display: flex;
  flex-direction: column;
  gap: 14px;
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  border-radius: var(--raio-card, 14px);
  padding: 18px;
}
.cadastro h2 {
  font-size: 15px;
  font-weight: 700;
  margin: 0;
}
.linha {
  display: grid;
  gap: 12px;
  grid-template-columns: 1fr;
}
@media (min-width: 720px) {
  .linha {
    grid-template-columns: 1fr 1fr 1fr;
  }
}
.campo {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.campo label {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.dica {
  font-size: 12px;
  color: var(--cor-texto-fraco);
}
.botao {
  align-self: flex-start;
  height: 42px;
  padding: 0 18px;
  border: 0;
  border-radius: var(--raio-botao, 10px);
  background: var(--acento);
  color: #fff;
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}
.botao:hover {
  background: var(--acento-escuro);
}
.botao:disabled {
  opacity: 0.6;
  cursor: default;
}
.botao-sm {
  height: 36px;
  padding: 0 14px;
  font-size: 13px;
}
.lista {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  border-radius: var(--raio-card, 14px);
  padding: 14px 16px;
}
.item.inativo {
  opacity: 0.65;
}
.info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.nome-linha {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.email {
  font-size: 13px;
  color: var(--cor-texto-suave);
}
.tag {
  font-size: 11px;
  font-weight: 700;
  padding: 2px 8px;
  border-radius: 999px;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}
.tag-admin {
  background: var(--acento-suave);
  color: var(--acento-suave-texto);
}
.tag-inativo {
  background: var(--cor-card-sutil);
  color: var(--cor-texto-suave);
}
.tag-prov {
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
}
.acoes {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
}
.link {
  border: 0;
  background: none;
  font: inherit;
  font-size: 14px;
  font-weight: 600;
  color: var(--acento-texto);
  cursor: pointer;
  padding: 0;
}
.link:hover {
  text-decoration: underline;
}
.link:disabled {
  opacity: 0.6;
  cursor: default;
}
.link-perigo {
  color: var(--cor-erro-fg);
}
.edicao {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 100%;
}
.erro {
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
  padding: 10px 12px;
  border-radius: var(--raio-input, 10px);
  font-size: 14px;
  margin: 0;
}
</style>
