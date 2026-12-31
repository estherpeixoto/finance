<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Defina sua senha — Minhas Finanças' })

// Primeiro login: o usuário entrou com a senha provisória e precisa definir a sua.
// O guard global só deixa chegar aqui quem está logado; quem já tem senha definitiva é
// mandado para a home.
const { usuario, definirSenha } = useAuth()

const senha = ref('')
const confirmacao = ref('')
const erro = ref<string | null>(null)
const enviando = ref(false)

async function enviar() {
  if (enviando.value) return
  erro.value = null

  if (senha.value.length < 8) {
    erro.value = 'A senha precisa de ao menos 8 caracteres.'
    return
  }
  if (senha.value !== confirmacao.value) {
    erro.value = 'As duas senhas não são iguais.'
    return
  }

  enviando.value = true
  try {
    await definirSenha(senha.value, confirmacao.value)
    // Senha definida: reload de verdade para a home, zerando o estado.
    if (import.meta.client) location.href = '/'
  }
  catch (e) {
    const err = e as {
      response?: { status?: number }
      data?: { errors?: { password?: string[] } }
    }
    if (err?.response?.status === 422) {
      // Mensagem específica do servidor (ex.: senha igual à provisória) ou a regra geral.
      erro.value = err?.data?.errors?.password?.[0]
        ?? 'A senha precisa de ao menos 8 caracteres e as duas devem ser iguais.'
    }
    else {
      erro.value = 'Não foi possível salvar agora. Tente de novo em instantes.'
    }
    enviando.value = false
  }
}
</script>

<template>
  <div class="auth">
    <div class="marca">
      <span class="marca-ponto" />
      Minhas Finanças
    </div>
    <h1>Defina sua senha</h1>

    <form class="form" @submit.prevent="enviar">
      <p class="legenda">
        Este é seu primeiro acesso. Escolha uma senha própria para continuar.
      </p>
      <p v-if="erro" class="erro" role="alert">{{ erro }}</p>

      <!-- email read-only p/ o gerenciador de senhas associar a nova senha à conta. -->
      <input type="email" :value="usuario?.email ?? ''" autocomplete="username" readonly hidden>

      <div class="campo">
        <label for="senha">Nova senha</label>
        <input
          id="senha"
          v-model="senha"
          class="input"
          type="password"
          autocomplete="new-password"
          minlength="8"
          required
          autofocus
        >
        <span class="dica">Mínimo de 8 caracteres.</span>
      </div>

      <div class="campo">
        <label for="confirmacao">Confirmar senha</label>
        <input
          id="confirmacao"
          v-model="confirmacao"
          class="input"
          type="password"
          autocomplete="new-password"
          minlength="8"
          required
        >
      </div>

      <button type="submit" class="botao" :disabled="enviando">
        {{ enviando ? 'Salvando…' : 'Salvar e continuar' }}
      </button>
    </form>
  </div>
</template>

<style scoped>
.auth {
  padding: 40px 24px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
.marca {
  display: flex;
  align-items: center;
  gap: var(--s-2);
  font-size: 16px;
  font-weight: 700;
}
.marca-ponto {
  width: 12px;
  height: 12px;
  border-radius: 4px;
  background: var(--acento);
}
h1 {
  font-size: 22px;
  font-weight: 700;
  margin: 0;
}
.form {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.legenda {
  font-size: 14px;
  color: var(--cor-texto-suave);
  margin: 0;
}
.dica {
  font-size: 12px;
  color: var(--cor-texto-fraco);
}
.erro {
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
  padding: 10px 12px;
  border-radius: var(--raio-input);
  font-size: 14px;
  margin: 0;
}
</style>
