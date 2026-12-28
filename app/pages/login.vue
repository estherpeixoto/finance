<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Entrar — Minhas Finanças' })

const { entrar } = useAuth()

const email = ref('')
const senha = ref('')
const erro = ref<string | null>(null)
const enviando = ref(false)

async function enviar() {
  if (enviando.value) return
  erro.value = null
  enviando.value = true
  try {
    await entrar(email.value.trim(), senha.value)
    // Em caso de sucesso, `entrar` faz o reload para `/`.
  }
  catch (e) {
    const err = e as { response?: { status?: number }, data?: { errors?: { email?: string[] } } }
    const status = err?.response?.status
    if (status === 422) {
      // Credencial errada e excesso de tentativas vêm os dois como 422 no campo `email`
      // (mensagem do framework em inglês). Distingue o throttle pela menção a tempo/“many”.
      const msg = err?.data?.errors?.email?.[0] ?? ''
      erro.value = /many|second|minute|throttle/i.test(msg)
        ? 'Muitas tentativas. Aguarde um instante e tente de novo.'
        : 'E-mail ou senha incorretos.'
    }
    else {
      erro.value = 'Não foi possível entrar. Tente de novo.'
    }
    enviando.value = false
  }
}
</script>

<template>
  <div class="login">
    <div class="marca">
      <span class="marca-ponto" />
      Minhas Finanças
    </div>
    <h1>Entrar</h1>

    <form class="form" @submit.prevent="enviar">
      <p v-if="erro" class="erro" role="alert">{{ erro }}</p>

      <div class="campo">
        <label for="email">E-mail</label>
        <input
          id="email"
          v-model="email"
          class="input"
          type="email"
          autocomplete="username"
          inputmode="email"
          required
          autofocus
        >
      </div>

      <div class="campo">
        <label for="senha">Senha</label>
        <input
          id="senha"
          v-model="senha"
          class="input"
          type="password"
          autocomplete="current-password"
          required
        >
      </div>

      <button type="submit" class="botao" :disabled="enviando">
        {{ enviando ? 'Entrando…' : 'Entrar' }}
      </button>

      <NuxtLink to="/esqueci-senha" class="link-secundario">Esqueci minha senha</NuxtLink>
    </form>
  </div>
</template>

<style scoped>
.login {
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
.erro {
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
  padding: 10px 12px;
  border-radius: var(--raio-input);
  font-size: 14px;
  margin: 0;
}
.link-secundario {
  align-self: center;
  font-size: 14px;
  color: var(--acento-texto);
  text-decoration: none;
}
.link-secundario:hover {
  text-decoration: underline;
}
</style>
