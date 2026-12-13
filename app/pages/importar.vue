<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Importar fatura — Minhas Finanças' })

interface Cartao {
  id: number
  nome: string
  cor: string
}

interface Banco {
  id: string
  nome: string
}

interface ResultadoImport {
  importados: number
  duplicados: number
  ignoradas: number
  total: number
}

const { data: cartoes } = await useFetch<Cartao[]>('/api/cartoes', { default: () => [] })
const { data: bancos } = await useFetch<Banco[]>('/api/importadores', { default: () => [] })
const { cartaoId, definir } = useCartaoSelecionado()
if (cartoes.value.length && !cartoes.value.some(c => c.id === cartaoId.value)) {
  definir(cartoes.value[0]!.id)
}

const origem = ref<string>(bancos.value[0]?.id ?? '')
const vencimento = ref('')
const nomeArquivo = ref('')
const conteudo = ref('')
const linhasPrevia = ref(0)
const erro = ref<string | null>(null)
const enviando = ref(false)
const resultado = ref<ResultadoImport | null>(null)

const podeImportar = computed(() =>
  origem.value !== ''
  && cartaoId.value != null
  && /^\d{4}-\d{2}-\d{2}$/.test(vencimento.value)
  && conteudo.value.trim().length > 0,
)

async function aoEscolherArquivo(e: Event) {
  erro.value = null
  resultado.value = null
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  nomeArquivo.value = file.name
  conteudo.value = await file.text()
  // Prévia leve: linhas não vazias menos o cabeçalho.
  const naoVazias = conteudo.value.split(/\r?\n/).filter(l => l.trim()).length
  linhasPrevia.value = Math.max(0, naoVazias - 1)

  // Pré-preenche o vencimento a partir do nome do arquivo (ex.: Nubank_2027-01-14.csv).
  const m = file.name.match(/(\d{4}-\d{2}-\d{2})/)
  if (m) vencimento.value = m[1]!
  // Pré-seleciona o banco pelo começo do nome do arquivo.
  const banco = bancos.value.find(b => file.name.toLowerCase().startsWith(b.id))
  if (banco) origem.value = banco.id
}

async function importar() {
  if (!podeImportar.value) return
  erro.value = null
  resultado.value = null
  enviando.value = true
  try {
    resultado.value = await $fetch<ResultadoImport>('/api/importacoes', {
      method: 'POST',
      body: {
        origem: origem.value,
        cartaoId: cartaoId.value,
        vencimento: vencimento.value,
        conteudo: conteudo.value,
      },
    })
  }
  catch (e: unknown) {
    const err = e as { data?: { statusMessage?: string, message?: string } }
    erro.value = err.data?.statusMessage ?? err.data?.message ?? 'Não foi possível importar o arquivo.'
  }
  finally {
    enviando.value = false
  }
}
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/faturas" class="fechar" aria-label="Fechar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        Importar fatura
      </h1>
      <span class="espacador" />
    </header>

    <p v-if="!cartoes.length" class="aviso">
      Cadastre um cartão antes de importar.
      <NuxtLink to="/cartoes" class="link">
        Ir para Cartões
      </NuxtLink>
    </p>

    <form v-else class="form" @submit.prevent="importar">
      <p v-if="erro" class="erro" role="alert">
        {{ erro }}
      </p>

      <div class="campo">
        <label for="origem">Banco</label>
        <select id="origem" v-model="origem" class="input">
          <option v-for="b in bancos" :key="b.id" :value="b.id">
            {{ b.nome }}
          </option>
        </select>
      </div>

      <div class="campo">
        <label for="cartao">Cartão</label>
        <select
          id="cartao"
          class="input"
          :value="cartaoId"
          @change="definir(Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="c in cartoes" :key="c.id" :value="c.id">
            {{ c.nome }}
          </option>
        </select>
      </div>

      <div class="campo">
        <label for="arquivo">Arquivo CSV</label>
        <input id="arquivo" type="file" accept=".csv,text/csv" class="input-file" @change="aoEscolherArquivo">
        <span v-if="nomeArquivo" class="arquivo-info">
          {{ nomeArquivo }} · ~{{ linhasPrevia }} lançamentos
        </span>
      </div>

      <div class="campo">
        <label for="venc">Vencimento da fatura</label>
        <input id="venc" v-model="vencimento" type="date" class="input">
        <span class="dica">Define em qual fatura os lançamentos entram.</span>
      </div>

      <button type="submit" class="botao" :disabled="!podeImportar || enviando">
        {{ enviando ? 'Importando…' : 'Importar' }}
      </button>

      <div v-if="resultado" class="resultado" role="status">
        <p class="resultado-titulo">
          {{ resultado.importados }} importado(s), {{ resultado.duplicados }} já existia(m).
        </p>
        <p v-if="resultado.ignoradas" class="resultado-nota">
          {{ resultado.ignoradas }} linha(s) ignorada(s) (total/cabeçalho).
        </p>
        <NuxtLink to="/faturas" class="botao botao-ver">
          Ver fatura
        </NuxtLink>
      </div>
    </form>
  </div>
</template>

<style scoped>
.tela {
  flex-grow: 1;
  display: flex;
  flex-direction: column;
  padding: 16px 20px 32px;
  gap: 20px;
}
.topo {
  display: grid;
  grid-template-columns: 40px 1fr 40px;
  align-items: center;
}
.fechar {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  color: var(--cor-texto);
  text-decoration: none;
}
.fechar:hover {
  background: var(--cor-fundo);
}
.titulo {
  margin: 0;
  text-align: center;
  font-size: 17px;
  font-weight: 700;
}
.espacador {
  width: 40px;
}

.aviso {
  margin: 0;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  color: var(--cor-texto-suave);
  font-size: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.link {
  font-weight: 600;
  color: var(--acento);
  text-decoration: none;
}

.form {
  display: flex;
  flex-direction: column;
  gap: 18px;
}
.erro {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  background: #fdecec;
  color: #b42318;
  font-size: 13px;
  font-weight: 500;
}

.input-file {
  font: inherit;
  font-size: 14px;
  color: var(--cor-texto);
}
.arquivo-info {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.dica {
  font-size: 12px;
  color: var(--cor-texto-suave);
}

.resultado {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 16px;
  border-radius: var(--raio-card);
  background: #ddf3ee;
  border: 1px solid #b7e3d8;
}
.resultado-titulo {
  margin: 0;
  font-size: 14px;
  font-weight: 700;
  color: #08493f;
}
.resultado-nota {
  margin: 0;
  font-size: 12px;
  color: #08493f;
}
.botao-ver {
  display: flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
}
</style>
