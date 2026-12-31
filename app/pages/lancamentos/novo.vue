<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Novo lançamento — Minhas Finanças' })

interface Cartao {
  id: number
  nome: string
  cor: string
}

interface Categoria {
  id: number
  nome: string
}

interface Fatura {
  id: number
  mesReferencia: string
  dataVencimento: string
  status: 'aberta' | 'fechada' | 'paga'
}

const { data: cartoes } = await useFetch<Cartao[]>('/api/cartoes', { default: () => [] })
const { data: categorias } = await useFetch<Categoria[]>('/api/categorias', { default: () => [] })
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

const { cartaoId, definir } = useCartaoSelecionado()
// Garante que o cartão selecionado existe na lista; senão, cai no primeiro.
if (cartoes.value.length && !cartoes.value.some(c => c.id === cartaoId.value)) {
  definir(cartoes.value[0]!.id)
}

const valorTexto = ref('')
const descricao = ref('')
const categoriaId = ref<number | null>(null)
const numParcelas = ref(1)
const faturaId = ref<number | null>(null)
const faturas = ref<Fatura[]>([])
const maisOpcoes = ref(false)
const dataCompra = ref(hojeISO())
const erro = ref<string | null>(null)
const salvando = ref(false)

const valorCentavos = computed(() => parseBRL(valorTexto.value))
const parcelado = computed(() => numParcelas.value > 1)
const faturaSelecionada = computed(() => faturas.value.find(f => f.id === faturaId.value) ?? null)

const valorFormatado = computed(() =>
  valorCentavos.value > 0 ? formatarBRL(valorCentavos.value) : 'R$ 0,00',
)

// Data de hoje no fuso de São Paulo, em YYYY-MM-DD (en-CA já entrega nesse formato).
function hojeISO(): string {
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: 'America/Sao_Paulo',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(new Date())
}

// "2026-12" → "dezembro de 2026" (rótulo apenas; sem fuso).
function nomeMes(mesRef: string): string {
  const [ano, mes] = mesRef.split('-').map(Number)
  const d = new Date(ano!, (mes! - 1), 1)
  return new Intl.DateTimeFormat('pt-BR', { month: 'long', year: 'numeric' }).format(d)
}

async function carregarFaturas(id: number) {
  faturas.value = await api<Fatura[]>(`/api/cartoes/${id}/faturas`)
  const aberta = faturas.value.find(f => f.status === 'aberta')
  faturaId.value = (aberta ?? faturas.value[0])?.id ?? null
}

watch(cartaoId, (id) => {
  if (id != null) carregarFaturas(id)
}, { immediate: true })

const podeSalvar = computed(() =>
  valorCentavos.value > 0
  && descricao.value.trim().length > 0
  && categoriaId.value != null
  && faturaId.value != null,
)

async function salvar() {
  if (!podeSalvar.value) return
  erro.value = null
  salvando.value = true
  try {
    await $fetch('/api/compras', {
      method: 'POST',
      body: {
        descricao: descricao.value.trim(),
        categoriaId: categoriaId.value,
        valorTotalCentavos: valorCentavos.value,
        numParcelas: numParcelas.value,
        faturaId: faturaId.value,
        dataCompra: maisOpcoes.value ? dataCompra.value : null,
      },
    })
    await navigateTo('/')
  }
  catch (e: unknown) {
    const err = e as { data?: { statusMessage?: string, message?: string } }
    erro.value = err.data?.statusMessage ?? err.data?.message ?? 'Não foi possível salvar o lançamento.'
  }
  finally {
    salvando.value = false
  }
}
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/" class="fechar" aria-label="Fechar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        Novo lançamento
      </h1>
      <span class="espacador" />
    </header>

    <p v-if="!cartoes.length" class="sem-cartao">
      Cadastre um cartão antes de lançar uma compra.
      <NuxtLink to="/cartoes" class="link">
        Ir para Cartões
      </NuxtLink>
    </p>

    <form v-else class="form" @submit.prevent="salvar">
      <p v-if="erro" class="erro" role="alert">
        {{ erro }}
      </p>

      <div class="valor-bloco">
        <label for="valor" class="valor-rotulo">Valor</label>
        <div class="valor-campo">
          <span class="valor-prefixo">R$</span>
          <input
            id="valor"
            v-model="valorTexto"
            class="valor-input num"
            inputmode="decimal"
            placeholder="0,00"
          >
        </div>
      </div>

      <div class="campo">
        <label for="descricao">Descrição</label>
        <input id="descricao" v-model="descricao" class="input" placeholder="Ex.: Mercado">
      </div>

      <div class="campo">
        <span class="rotulo">Categoria</span>
        <div class="pills">
          <button
            v-for="c in categorias"
            :key="c.id"
            type="button"
            class="pill"
            :class="{ ativo: categoriaId === c.id }"
            :aria-pressed="categoriaId === c.id"
            @click="categoriaId = c.id"
          >
            {{ c.nome }}
          </button>
        </div>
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
        <span class="rotulo">Parcelas</span>
        <div class="stepper">
          <button
            type="button"
            class="stepper-botao"
            aria-label="Menos uma parcela"
            :disabled="numParcelas <= 1"
            @click="numParcelas = Math.max(1, numParcelas - 1)"
          >
            −
          </button>
          <span class="stepper-valor num">{{ numParcelas }}x</span>
          <button
            type="button"
            class="stepper-botao"
            aria-label="Mais uma parcela"
            :disabled="numParcelas >= 24"
            @click="numParcelas = Math.min(24, numParcelas + 1)"
          >
            +
          </button>
          <span v-if="parcelado && valorCentavos > 0" class="stepper-info num">
            {{ formatarBRL(Math.floor(valorCentavos / numParcelas)) }}/mês
          </span>
        </div>
      </div>

      <div class="campo">
        <label for="fatura">Fatura</label>
        <select id="fatura" v-model="faturaId" class="input">
          <option v-for="f in faturas" :key="f.id" :value="f.id">
            {{ nomeMes(f.mesReferencia) }}{{ f.status === 'aberta' ? ' (aberta)' : '' }}
          </option>
        </select>
        <p v-if="parcelado && faturaSelecionada" class="dica">
          Parcela 1 em {{ nomeMes(faturaSelecionada.mesReferencia) }}, as demais nas faturas seguintes.
        </p>
      </div>

      <button type="button" class="mais" @click="maisOpcoes = !maisOpcoes">
        {{ maisOpcoes ? '− Menos opções' : '+ Mais opções' }}
      </button>

      <div v-if="maisOpcoes" class="campo">
        <label for="data">Data da compra</label>
        <input id="data" v-model="dataCompra" type="date" class="input">
      </div>

      <div class="total">
        <span>Total</span>
        <span class="total-valor num">{{ valorFormatado }}</span>
      </div>

      <button type="submit" class="botao" :disabled="!podeSalvar || salvando">
        {{ salvando ? 'Salvando…' : 'Salvar lançamento' }}
      </button>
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

.sem-cartao {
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

.valor-bloco {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 12px 0 8px;
}
.valor-rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.valor-campo {
  display: flex;
  align-items: baseline;
  gap: 6px;
}
.valor-prefixo {
  font-size: 22px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.valor-input {
  width: 180px;
  border: none;
  background: transparent;
  font-size: 44px;
  font-weight: 700;
  text-align: center;
  color: var(--cor-texto);
  padding: 0;
}
.valor-input:focus {
  outline: none;
}

.campo {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.campo label,
.rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}

.pills {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.pill {
  padding: 8px 14px;
  border-radius: 999px;
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 14px;
  color: var(--cor-texto);
  cursor: pointer;
}
.pill.ativo {
  background: var(--acento);
  border-color: var(--acento);
  color: #fff;
  font-weight: 600;
}

.stepper {
  display: flex;
  align-items: center;
  gap: 14px;
}
.stepper-botao {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font-size: 22px;
  line-height: 1;
  color: var(--cor-texto);
  cursor: pointer;
}
.stepper-botao:disabled {
  opacity: 0.4;
  cursor: default;
}
.stepper-valor {
  font-size: 18px;
  font-weight: 700;
  min-width: 42px;
  text-align: center;
}
.stepper-info {
  font-size: 13px;
  color: var(--cor-texto-suave);
}

.dica {
  margin: 0;
  font-size: 12px;
  color: var(--cor-texto-suave);
}

.mais {
  align-self: flex-start;
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  font-size: 14px;
  font-weight: 600;
  color: var(--acento-texto);
  cursor: pointer;
}

.total {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: 8px;
  border-top: 1px solid var(--cor-borda);
  font-size: 14px;
  color: var(--cor-texto-suave);
}
.total-valor {
  font-size: 20px;
  font-weight: 700;
  color: var(--cor-texto);
}
</style>
