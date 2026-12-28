<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Conciliação — Minhas Finanças' })

interface Cartao {
  id: number
  nome: string
  cor: string
}

interface Banco {
  id: string
  nome: string
  binario: boolean
}

interface ResultadoImport {
  importados: number
  duplicados: number
  ignoradas: number
  total: number
  vencimento: string
}

const { data: cartoes } = await useFetch<Cartao[]>('/api/cartoes', { default: () => [] })
const { data: bancos } = await useFetch<Banco[]>('/api/importadores', { default: () => [] })
const { cartaoId, definir } = useCartaoSelecionado()
if (cartoes.value.length && !cartoes.value.some(c => c.id === cartaoId.value)) {
  definir(cartoes.value[0]!.id)
}

const origem = ref<string>(bancos.value[0]?.id ?? '')
const vencimento = ref('')
const arquivo = ref<File | null>(null)
const nomeArquivo = ref('')
const conteudo = ref('')
const linhasPrevia = ref(0)
const erro = ref<string | null>(null)
const enviando = ref(false)
const resultado = ref<ResultadoImport | null>(null)

const bancoAtual = computed(() => bancos.value.find(b => b.id === origem.value) ?? null)
const ehBinario = computed(() => bancoAtual.value?.binario ?? false)

const podeImportar = computed(() =>
  origem.value !== ''
  && cartaoId.value != null
  && conteudo.value.trim().length > 0
  // CSV precisa do vencimento no formulário; xlsx (binário) detecta do próprio arquivo.
  && (ehBinario.value || /^\d{4}-\d{2}-\d{2}$/.test(vencimento.value)),
)

/** Lê o arquivo binário como base64 (sem o prefixo data:). */
function lerBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const r = new FileReader()
    r.onload = () => resolve(String(r.result).split(',')[1] ?? '')
    r.onerror = () => reject(r.error)
    r.readAsDataURL(file)
  })
}

/** Lê o arquivo escolhido no formato do banco atual: base64 (xlsx) ou texto (CSV). */
async function lerArquivo() {
  const file = arquivo.value
  if (!file) return
  if (ehBinario.value) {
    conteudo.value = await lerBase64(file)
    linhasPrevia.value = 0 // xlsx: sem prévia por linhas
  }
  else {
    conteudo.value = await file.text()
    const naoVazias = conteudo.value.split(/\r?\n/).filter(l => l.trim()).length
    linhasPrevia.value = Math.max(0, naoVazias - 1)
  }
}

async function aoEscolherArquivo(e: Event) {
  erro.value = null
  resultado.value = null
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  arquivo.value = file
  nomeArquivo.value = file.name
  const nome = file.name.toLowerCase()

  // Pré-seleciona o banco se o nome do arquivo contém o id (ex.: fatura-inter-…);
  // senão, pela extensão (xlsx → primeiro banco binário, csv → primeiro de texto).
  const banco = bancos.value.find(b => nome.includes(b.id))
    ?? (nome.endsWith('.xlsx') !== ehBinario.value
      ? bancos.value.find(b => b.binario === nome.endsWith('.xlsx'))
      : undefined)
  if (banco) origem.value = banco.id

  await lerArquivo()

  // Pré-preenche o vencimento a partir do nome do arquivo (ex.: Nubank_2027-01-14.csv).
  const m = file.name.match(/(\d{4}-\d{2}-\d{2})/)
  if (m) vencimento.value = m[1]!
}

// Trocar o banco depois de escolher o arquivo relê no formato certo.
watch(origem, () => lerArquivo())

// "2027-01-10" → "10/01/2027" (fatiamento, sem fuso).
function dataBR(iso: string): string {
  const [ano, mes, dia] = iso.split('-')
  return `${dia}/${mes}/${ano}`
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
        Conciliação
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
        <label for="arquivo">Arquivo (CSV ou .xlsx)</label>
        <input
          id="arquivo"
          type="file"
          accept=".csv,text/csv,.xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
          class="input-file"
          @change="aoEscolherArquivo"
        >
        <span v-if="nomeArquivo" class="arquivo-info">
          {{ nomeArquivo }}<template v-if="!ehBinario"> · ~{{ linhasPrevia }} lançamentos</template>
        </span>
      </div>

      <div class="campo">
        <label for="venc">Vencimento da fatura{{ ehBinario ? ' (opcional)' : '' }}</label>
        <input id="venc" v-model="vencimento" type="date" class="input">
        <span class="dica">
          {{ ehBinario
            ? 'O Itaú já traz o vencimento na planilha. Preencha só para forçar outra fatura.'
            : 'Define em qual fatura os lançamentos entram.' }}
        </span>
      </div>

      <button type="submit" class="botao" :disabled="!podeImportar || enviando">
        {{ enviando ? 'Importando…' : 'Importar' }}
      </button>

      <div v-if="resultado" class="resultado" role="status">
        <p class="resultado-titulo">
          {{ resultado.importados }} importado(s), {{ resultado.duplicados }} já existia(m).
        </p>
        <p v-if="resultado.ignoradas" class="resultado-nota">
          {{ resultado.ignoradas }} linha(s) ignorada(s) (cabeçalho, total ou pagamento da fatura).
        </p>
        <p class="resultado-nota">
          Fatura de vencimento {{ dataBR(resultado.vencimento) }}.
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
  background: var(--cor-card-sutil);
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
  color: var(--acento-texto);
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
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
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
  background: var(--acento-suave);
  border: 1px solid var(--acento-suave);
}
.resultado-titulo {
  margin: 0;
  font-size: 14px;
  font-weight: 700;
  color: var(--acento-suave-texto);
}
.resultado-nota {
  margin: 0;
  font-size: 12px;
  color: var(--acento-suave-texto);
}
.botao-ver {
  display: flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
}
</style>
