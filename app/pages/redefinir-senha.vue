<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Redefinir senha — Minhas Finanças' })

const route = useRoute()
const { redefinirSenha } = useAuth()

// token e email vêm do link do e-mail.
const token = String(route.query.token ?? '')
const email = String(route.query.email ?? '')
const linkValido = computed(() => token !== '' && email !== '')

const senha = ref('')
const confirmacao = ref('')
const erro = ref<string | null>(null)
const enviando = ref(false)
const pronto = ref(false)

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
    await redefinirSenha({ token, email, senha: senha.value, confirmacao: confirmacao.value })
    pronto.value = true
  }
  catch (e) {
    const err = e as {
      response?: { status?: number }
      data?: { errors?: { email?: string[], password?: string[] } }
    }
    if (err?.response?.status === 422) {
      // Erro no `email` = token inválido/expirado; no `password` = senha fraca/não confere.
      erro.value = err?.data?.errors?.password
        ? 'A senha precisa de ao menos 8 caracteres e as duas devem ser iguais.'
        : 'Este link é inválido ou expirou. Peça um novo em "Esqueci minha senha".'
    }
    else {
      erro.value = 'Não foi possível redefinir agora. Tente de novo em instantes.'
    }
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
    <h1>Redefinir senha</h1>

    <div v-if="pronto" class="form">
      <p class="aviso">Senha redefinida! Já pode entrar com a nova senha.</p>
      <NuxtLink to="/login" class="botao botao-link">Entrar</NuxtLink>
    </div>

    <div v-else-if="!linkValido" class="form">
      <p class="erro" role="alert">
        Este link é inválido ou está incompleto. Peça um novo link de redefinição.
      </p>
      <NuxtLink to="/esqueci-senha" class="link-secundario">Pedir novo link</NuxtLink>
    </div>

    <form v-else class="form" @submit.prevent="enviar">
      <p class="legenda">Criando uma nova senha para <strong>{{ email }}</strong>.</p>
      <p v-if="erro" class="erro" role="alert">{{ erro }}</p>

      <!-- email read-only p/ o gerenciador de senhas associar a nova senha à conta. -->
      <input type="email" :value="email" autocomplete="username" readonly hidden>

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
        {{ enviando ? 'Salvando…' : 'Redefinir senha' }}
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
.dica {
  font-size: 12px;
  color: var(--cor-texto-fraco);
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
.botao-link {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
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
