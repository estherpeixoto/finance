<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Esqueci minha senha — Minhas Finanças' })

const { esqueciSenha } = useAuth()

const email = ref('')
const erro = ref<string | null>(null)
const enviando = ref(false)
const enviado = ref(false)

async function enviar() {
  if (enviando.value) return
  erro.value = null
  enviando.value = true
  try {
    await esqueciSenha(email.value.trim())
    enviado.value = true
  }
  catch {
    erro.value = 'Não foi possível enviar agora. Tente de novo em instantes.'
  }
  finally {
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
    <h1>Esqueci minha senha</h1>

    <!-- Mensagem neutra: não revela se existe conta com esse e-mail. -->
    <div v-if="enviado" class="form">
      <p class="aviso">
        Se existe uma conta com esse e-mail, enviamos um link para redefinir a senha.
        Confira sua caixa de entrada.
      </p>
      <NuxtLink to="/login" class="link-secundario">Voltar para entrar</NuxtLink>
    </div>

    <form v-else class="form" @submit.prevent="enviar">
      <p class="legenda">Informe seu e-mail e enviaremos um link para criar uma nova senha.</p>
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

      <button type="submit" class="botao" :disabled="enviando">
        {{ enviando ? 'Enviando…' : 'Enviar link' }}
      </button>

      <NuxtLink to="/login" class="link-secundario">Voltar para entrar</NuxtLink>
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
.aviso {
  background: var(--acento-suave);
  color: var(--acento-suave-texto);
  padding: 12px 14px;
  border-radius: var(--raio-input);
  font-size: 14px;
  margin: 0;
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
