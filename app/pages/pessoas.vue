<script setup lang="ts">
useHead({ title: 'Pessoas — Minhas Finanças' })

interface PessoaResumo {
  pessoaId: number
  pessoa: string
  aReceberCentavos: number
}

const pessoas = ref<PessoaResumo[]>([])
const novoNome = ref('')
const salvando = ref(false)
const erro = ref<string | null>(null)

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function carregar() {
  pessoas.value = await $fetch<PessoaResumo[]>('/api/pessoas/resumo')
}
await carregar()

const totalAReceber = computed(() =>
  pessoas.value.reduce((s, p) => s + p.aReceberCentavos, 0),
)

async function adicionar() {
  const nome = novoNome.value.trim()
  if (!nome) return
  erro.value = null
  salvando.value = true
  try {
    await $fetch('/api/pessoas', { method: 'POST', body: { nome } })
    novoNome.value = ''
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível cadastrar.')
  }
  finally {
    salvando.value = false
  }
}
</script>

<template>
  <div class="pagina">
    <h1 class="titulo">
      Pessoas
    </h1>

    <div v-if="pessoas.length" class="card-total">
      <span>Total a receber</span>
      <strong class="num">{{ formatarBRL(totalAReceber) }}</strong>
    </div>

    <p v-if="erro" class="erro" role="alert">
      {{ erro }}
    </p>

    <form class="form-add" @submit.prevent="adicionar">
      <input v-model="novoNome" class="input" placeholder="Nome da pessoa" aria-label="Nome da pessoa">
      <button type="submit" class="botao botao-add" :disabled="salvando">
        +
      </button>
    </form>

    <section v-if="pessoas.length" class="lista-card">
      <div v-for="p in pessoas" :key="p.pessoaId" class="item">
        <span class="item-nome">{{ p.pessoa }}</span>
        <span class="item-valor num" :class="{ zero: p.aReceberCentavos === 0 }">
          {{ p.aReceberCentavos > 0 ? formatarBRL(p.aReceberCentavos) : 'em dia' }}
        </span>
      </div>
    </section>
    <p v-else class="vazio">
      Nenhuma pessoa cadastrada. Adicione acima ou divida uma despesa na fatura.
    </p>
  </div>
</template>

<style scoped>
.pagina {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.titulo {
  margin: 0;
  font-size: 22px;
  font-weight: 700;
}

.card-total {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 18px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
  font-size: 14px;
  color: var(--cor-texto-suave);
}
.card-total strong {
  font-size: 20px;
  color: var(--acento-texto);
}

.erro {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
  font-size: 13px;
  font-weight: 500;
}

.form-add {
  display: flex;
  gap: 8px;
}
.form-add .input {
  flex: 1;
}
.botao-add {
  width: 48px;
  flex-shrink: 0;
  font-size: 22px;
  padding: 0;
}

.lista-card {
  display: flex;
  flex-direction: column;
  padding: 4px 16px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 14px 0;
  border-bottom: 1px solid var(--cor-borda);
}
.item:last-child {
  border-bottom: none;
}
.item-nome {
  font-size: 14px;
  font-weight: 600;
}
.item-valor {
  font-size: 14px;
  font-weight: 600;
  color: var(--acento-texto);
}
.item-valor.zero {
  color: var(--cor-texto-suave);
  font-weight: 500;
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}

/* Desktop: lista simples — largura de leitura confortável. */
@media (min-width: 900px) {
  .pagina {
    max-width: 560px;
  }
}
</style>
