<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Lançamento — Minhas Finanças' })

interface Detalhe {
  parcelaId: number
  numero: number
  valorCentavos: number
  compra: {
    id: number
    descricao: string
    tituloOriginal: string | null
    numParcelas: number
    dataCompra: string | null
    origem: string | null
    arquivada: boolean
    arquivadaEm: string | null
    categoria: string
  }
  fatura: { id: number, mesReferencia: string }
  divisao: {
    valorParcelaCentavos: number
    divididoCentavos: number
    aReceberCentavos: number
    suaParteCentavos: number
  }
}

const route = useRoute()
const parcelaId = Number(route.params.parcelaId)
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

const dado = ref<Detalhe | null>(null)
const erro = ref<string | null>(null)

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function carregar() {
  dado.value = await api<Detalhe>(`/api/parcelas/${parcelaId}`)
}
await carregar()

// "2026-12-07" → "07/12/2026" (fatiamento, sem fuso).
function dataBR(iso: string): string {
  const [ano, mes, dia] = iso.split('-')
  return `${dia}/${mes}/${ano}`
}

const temParcelas = computed(() => (dado.value?.compra.numParcelas ?? 1) > 1)
const temDivisao = computed(() => (dado.value?.divisao.divididoCentavos ?? 0) > 0)

// Editar o nome "fantasia".
const editandoNome = ref(false)
const nomeEditado = ref('')
const salvandoNome = ref(false)

function abrirEdicaoNome() {
  if (!dado.value) return
  nomeEditado.value = dado.value.compra.descricao
  editandoNome.value = true
}
async function salvarNome() {
  if (!dado.value) return
  const nome = nomeEditado.value.trim()
  if (!nome) return
  salvandoNome.value = true
  erro.value = null
  try {
    await $fetch(`/api/compras/${dado.value.compra.id}/nome`, { method: 'PUT', body: { descricao: nome } })
    editandoNome.value = false
    await carregar()
  }
  catch (e: unknown) {
    erro.value = mensagemErro(e, 'Não foi possível renomear o lançamento.')
  }
  finally {
    salvandoNome.value = false
  }
}

// Arquivar / desarquivar.
const arquivando = ref(false)
async function alternarArquivo() {
  if (!dado.value) return
  arquivando.value = true
  erro.value = null
  try {
    await $fetch(`/api/compras/${dado.value.compra.id}/arquivamento`, {
      method: 'PUT',
      body: { arquivar: !dado.value.compra.arquivada },
    })
    await carregar()
  }
  catch (e: unknown) {
    erro.value = mensagemErro(e, 'Não foi possível arquivar o lançamento.')
  }
  finally {
    arquivando.value = false
  }
}
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/faturas" class="fechar" aria-label="Voltar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        Lançamento
      </h1>
      <span class="espacador" />
    </header>

    <p v-if="erro" class="erro" role="alert">
      {{ erro }}
    </p>

    <template v-if="dado">
      <div class="cabeca">
        <span v-if="dado.compra.arquivada" class="tag-arquivado">Arquivado</span>
        <span class="valor num">{{ formatarBRL(dado.valorCentavos) }}</span>
        <span class="meta">
          {{ dado.compra.categoria }}<template v-if="temParcelas"> · parcela {{ dado.numero }}/{{ dado.compra.numParcelas }}</template>
        </span>
      </div>

      <div class="bloco">
        <div v-if="!editandoNome" class="linha-info">
          <div class="linha-texto">
            <span class="rotulo">Descrição</span>
            <span class="valor-info">{{ dado.compra.descricao }}</span>
          </div>
          <button type="button" class="link-acao" @click="abrirEdicaoNome">
            Editar
          </button>
        </div>
        <form v-else class="editar-nome" @submit.prevent="salvarNome">
          <input v-model="nomeEditado" class="input" aria-label="Descrição do lançamento">
          <div class="editar-acoes">
            <button type="button" class="link-acao" @click="editandoNome = false">
              Cancelar
            </button>
            <button type="submit" class="link-acao forte" :disabled="salvandoNome">
              Salvar
            </button>
          </div>
        </form>

        <div v-if="dado.compra.tituloOriginal" class="linha-info">
          <div class="linha-texto">
            <span class="rotulo">Original (extrato)</span>
            <span class="valor-info fraco">{{ dado.compra.tituloOriginal }}</span>
          </div>
        </div>

        <div v-if="dado.compra.dataCompra" class="linha-info">
          <div class="linha-texto">
            <span class="rotulo">Data da compra</span>
            <span class="valor-info">{{ dataBR(dado.compra.dataCompra) }}</span>
          </div>
        </div>
      </div>

      <div class="bloco">
        <div class="linha-info">
          <div class="linha-texto">
            <span class="rotulo">Divisão</span>
            <span class="valor-info">
              <template v-if="temDivisao">
                Sua parte {{ formatarBRL(dado.divisao.suaParteCentavos) }}
                <template v-if="dado.divisao.aReceberCentavos > 0"> · a receber {{ formatarBRL(dado.divisao.aReceberCentavos) }}</template>
              </template>
              <template v-else>Não dividido</template>
            </span>
          </div>
          <NuxtLink :to="`/lancamentos/${parcelaId}/dividir`" class="link-acao forte">
            {{ temDivisao ? 'Editar' : 'Dividir' }}
          </NuxtLink>
        </div>
      </div>

      <button type="button" class="botao botao-secundario" :disabled="arquivando" @click="alternarArquivo">
        {{ dado.compra.arquivada ? 'Desarquivar lançamento' : 'Arquivar lançamento' }}
      </button>
      <p class="dica">
        Arquivar tira o lançamento do total da fatura e manda para "Arquivados". Não volta na reimportação do extrato.
      </p>
    </template>
  </div>
</template>

<style scoped>
.tela {
  flex-grow: 1;
  display: flex;
  flex-direction: column;
  padding: 16px 20px 32px;
  gap: 18px;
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

.erro {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--cor-erro-bg);
  color: var(--cor-erro-fg);
  font-size: 13px;
  font-weight: 500;
}

.cabeca {
  display: flex;
  flex-direction: column;
  gap: 4px;
  align-items: flex-start;
}
.tag-arquivado {
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.4px;
  color: var(--cor-texto-suave);
  background: var(--cor-card-sutil);
  border: 1px solid var(--cor-borda);
  padding: 2px 8px;
  border-radius: 8px;
}
.valor {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.5px;
}
.meta {
  font-size: 13px;
  color: var(--cor-texto-suave);
}

.bloco {
  display: flex;
  flex-direction: column;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
  padding: 4px 16px;
}
.linha-info {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 14px 0;
  border-bottom: 1px solid var(--cor-borda);
}
.linha-info:last-child {
  border-bottom: none;
}
.linha-texto {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}
.rotulo {
  font-size: 12px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.valor-info {
  font-size: 14px;
  color: var(--cor-texto);
}
.valor-info.fraco {
  color: var(--cor-texto-suave);
  font-size: 13px;
}

.editar-nome {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 0;
}
.editar-acoes {
  display: flex;
  justify-content: flex-end;
  gap: 16px;
}
.link-acao {
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  cursor: pointer;
  text-decoration: none;
  white-space: nowrap;
}
.link-acao.forte {
  color: var(--acento-texto);
}

.dica {
  margin: 0;
  font-size: 12px;
  color: var(--cor-texto-suave);
}
</style>
