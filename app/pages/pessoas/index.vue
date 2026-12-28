<script setup lang="ts">
useHead({ title: 'Pessoas — Minhas Finanças' })

interface PessoaResumo {
  pessoaId: number
  pessoa: string
  aReceberCentavos: number
}
interface MeuResumo {
  devoCentavos: number
  aReceberCentavos: number
  liquidoCentavos: number
}

const pessoas = ref<PessoaResumo[]>([])
const eu = ref<MeuResumo | null>(null)
const novoNome = ref('')
const salvando = ref(false)
const erro = ref<string | null>(null)
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function carregar() {
  const [lista, meu] = await Promise.all([
    api<PessoaResumo[]>('/api/pessoas/resumo'),
    api<MeuResumo>('/api/pessoas/eu'),
  ])
  pessoas.value = lista
  eu.value = meu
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

    <section v-if="eu || pessoas.length" class="lista-card">
      <div v-if="eu" class="item item-eu">
        <div class="item-textos">
          <span class="item-nome">Você<span class="eu-tag">{{ eu.liquidoCentavos < 0 ? 'a receber' : 'a pagar' }}</span></span>
          <span class="item-sub">{{ formatarBRL(eu.devoCentavos) }} em aberto − {{ formatarBRL(eu.aReceberCentavos) }} a receber</span>
        </div>
        <span class="item-valor num eu-valor" :class="{ positivo: eu.liquidoCentavos < 0 }">
          {{ formatarBRL(eu.liquidoCentavos) }}
        </span>
      </div>

      <NuxtLink
        v-for="p in pessoas"
        :key="p.pessoaId"
        :to="`/pessoas/${p.pessoaId}`"
        class="item"
      >
        <span class="item-nome">{{ p.pessoa }}</span>
        <span class="item-direita">
          <span class="item-valor num" :class="{ zero: p.aReceberCentavos === 0 }">
            {{ p.aReceberCentavos > 0 ? formatarBRL(p.aReceberCentavos) : 'em dia' }}
          </span>
          <svg class="chevron" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>
        </span>
      </NuxtLink>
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
  gap: 12px;
  padding: 14px 0;
  border-bottom: 1px solid var(--cor-borda);
  text-decoration: none;
  color: inherit;
}
.item:last-child {
  border-bottom: none;
}
.item-nome {
  font-size: 14px;
  font-weight: 600;
}
.item-direita {
  display: flex;
  align-items: center;
  gap: 8px;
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

/* Minha linha: "quanto eu devo, líquido" — destacada e não clicável. */
.item-eu {
  gap: 12px;
  background: var(--cor-card-sutil);
  margin: 4px -16px 0;
  padding: 14px 16px;
  border-bottom: 1px solid var(--cor-borda);
}
.item-textos {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.eu-tag {
  margin-left: 8px;
  font-size: 11px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  text-transform: uppercase;
  letter-spacing: 0.3px;
}
.item-sub {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.eu-valor {
  color: var(--cor-texto);
}
.eu-valor.positivo {
  color: var(--acento-texto);
}
.chevron {
  color: var(--cor-texto-suave);
  flex-shrink: 0;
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
