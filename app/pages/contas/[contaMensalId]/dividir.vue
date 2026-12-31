<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Dividir conta — Minhas Finanças' })

interface DivisaoItem {
  id: number
  pessoaId: number
  pessoa: string
  valorCentavos: number
  recebidoEm: string | null
  status: 'em aberto' | 'recebido'
}
interface Resumo {
  valorCentavos: number
  divididoCentavos: number
  aReceberCentavos: number
  suaParteCentavos: number
}
interface Pessoa {
  id: number
  nome: string
}

const route = useRoute()
const contaMensalId = Number(route.params.contaMensalId)
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

const resumo = ref<Resumo | null>(null)
const itens = ref<DivisaoItem[]>([])
const pessoas = ref<Pessoa[]>([])
const erro = ref<string | null>(null)

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function carregar() {
  const dados = await api<{ resumo: Resumo, itens: DivisaoItem[] }>(`/api/contas-mensais/${contaMensalId}/divisoes`)
  resumo.value = dados.resumo
  itens.value = dados.itens
}
async function carregarPessoas() {
  pessoas.value = await api<Pessoa[]>('/api/pessoas')
}
await Promise.all([carregar(), carregarPessoas()])

// Adicionar uma pessoa à divisão.
const novoNome = ref('')
const novoValor = ref('')
const adicionando = ref(false)

async function adicionar() {
  const nome = novoNome.value.trim()
  const valorCentavos = parseBRL(novoValor.value)
  if (!nome || valorCentavos <= 0) {
    erro.value = 'Informe a pessoa e um valor maior que zero.'
    return
  }
  erro.value = null
  adicionando.value = true
  try {
    await $fetch(`/api/contas-mensais/${contaMensalId}/divisoes`, {
      method: 'POST',
      body: { nome, valorCentavos },
    })
    novoNome.value = ''
    novoValor.value = ''
    await Promise.all([carregar(), carregarPessoas()])
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível adicionar.')
  }
  finally {
    adicionando.value = false
  }
}

// Editar o valor de uma divisão.
const editandoId = ref<number | null>(null)
const valorEditado = ref('')
function abrirEdicao(d: DivisaoItem) {
  editandoId.value = d.id
  valorEditado.value = (d.valorCentavos / 100).toFixed(2).replace('.', ',')
}
async function salvarValor(d: DivisaoItem) {
  const valorCentavos = parseBRL(valorEditado.value)
  if (valorCentavos <= 0) return
  erro.value = null
  try {
    await $fetch(`/api/divisoes-conta/${d.id}`, { method: 'PUT', body: { valorCentavos } })
    editandoId.value = null
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível salvar o valor.')
  }
}

async function alternarRecebido(d: DivisaoItem) {
  erro.value = null
  try {
    await $fetch(`/api/divisoes-conta/${d.id}/recebimento`, {
      method: 'PUT',
      body: { recebido: !d.recebidoEm },
    })
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível atualizar.')
  }
}

async function remover(d: DivisaoItem) {
  erro.value = null
  try {
    await $fetch(`/api/divisoes-conta/${d.id}`, { method: 'DELETE' })
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível remover.')
  }
}

// Dividir igualmente entre pessoas selecionadas (substitui a divisão atual).
const mostrarIgual = ref(false)
const selecionados = ref<number[]>([])
const incluirMinhaParte = ref(true)
const dividindo = ref(false)

async function dividirIgual() {
  if (!selecionados.value.length) {
    erro.value = 'Selecione ao menos uma pessoa.'
    return
  }
  erro.value = null
  dividindo.value = true
  try {
    await $fetch(`/api/contas-mensais/${contaMensalId}/divisoes/igual`, {
      method: 'POST',
      body: { pessoaIds: selecionados.value, incluirMinhaParte: incluirMinhaParte.value },
    })
    mostrarIgual.value = false
    selecionados.value = []
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível dividir.')
  }
  finally {
    dividindo.value = false
  }
}
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/contas" class="fechar" aria-label="Fechar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        Dividir conta
      </h1>
      <span class="espacador" />
    </header>

    <p class="nota">
      A divisão fica salva e se repete nos próximos meses, acompanhando o valor na mesma proporção.
    </p>

    <p v-if="erro" class="erro" role="alert">
      {{ erro }}
    </p>

    <div v-if="resumo" class="resumo">
      <div class="resumo-linha">
        <span>Valor da conta</span>
        <strong class="num">{{ formatarBRL(resumo.valorCentavos) }}</strong>
      </div>
      <div class="resumo-linha">
        <span>Sua parte</span>
        <strong class="num">{{ formatarBRL(resumo.suaParteCentavos) }}</strong>
      </div>
      <div class="resumo-linha destaque">
        <span>A receber</span>
        <strong class="num">{{ formatarBRL(resumo.aReceberCentavos) }}</strong>
      </div>
    </div>

    <section v-if="itens.length" class="lista-card">
      <div v-for="d in itens" :key="d.id" class="item" :class="{ recebido: d.status === 'recebido' }">
        <div class="item-info">
          <span class="item-nome">{{ d.pessoa }}</span>
          <span v-if="d.status === 'recebido'" class="item-status">recebido</span>
        </div>

        <form v-if="editandoId === d.id" class="editar-valor" @submit.prevent="salvarValor(d)">
          <input v-model="valorEditado" inputmode="decimal" class="input input-valor" aria-label="Valor">
          <button type="submit" class="link-acao forte">
            Salvar
          </button>
          <button type="button" class="link-acao" @click="editandoId = null">
            Cancelar
          </button>
        </form>

        <div v-else class="item-direita">
          <span class="item-valor num">{{ formatarBRL(d.valorCentavos) }}</span>
          <button type="button" class="icone" :aria-label="d.recebidoEm ? 'Desfazer recebimento' : 'Marcar recebido'" @click="alternarRecebido(d)">
            <svg v-if="d.recebidoEm" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6L9 17l-5-5" /></svg>
            <svg v-else width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9" /></svg>
          </button>
          <button type="button" class="icone" aria-label="Editar valor" @click="abrirEdicao(d)">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" /></svg>
          </button>
          <button type="button" class="icone" aria-label="Remover" @click="remover(d)">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14" /></svg>
          </button>
        </div>
      </div>
    </section>
    <p v-else class="vazio">
      Ninguém nesta divisão ainda.
    </p>

    <form class="form-add" @submit.prevent="adicionar">
      <h2 class="secao">
        Adicionar pessoa
      </h2>
      <div class="add-linha">
        <input
          v-model="novoNome"
          class="input"
          list="pessoas-sugestoes"
          placeholder="Nome"
          aria-label="Nome da pessoa"
        >
        <datalist id="pessoas-sugestoes">
          <option v-for="p in pessoas" :key="p.id" :value="p.nome" />
        </datalist>
        <input
          v-model="novoValor"
          inputmode="decimal"
          class="input input-valor"
          placeholder="0,00"
          aria-label="Valor"
        >
        <button type="submit" class="botao botao-add" :disabled="adicionando">
          +
        </button>
      </div>
    </form>

    <section class="igual">
      <button v-if="!mostrarIgual" type="button" class="botao botao-secundario" @click="mostrarIgual = true">
        Dividir igualmente
      </button>

      <div v-else class="igual-painel">
        <h2 class="secao">
          Dividir igualmente
        </h2>
        <p class="dica">
          Substitui a divisão atual desta conta.
        </p>

        <p v-if="!pessoas.length" class="dica">
          Cadastre pessoas usando "Adicionar pessoa" acima.
        </p>
        <div v-else class="pessoas-check">
          <label v-for="p in pessoas" :key="p.id" class="check">
            <input v-model="selecionados" type="checkbox" :value="p.id">
            {{ p.nome }}
          </label>
        </div>

        <label class="check">
          <input v-model="incluirMinhaParte" type="checkbox">
          Incluir a minha parte (a sobra fica comigo)
        </label>

        <div class="acoes">
          <button type="button" class="botao botao-secundario" @click="mostrarIgual = false">
            Cancelar
          </button>
          <button type="button" class="botao" :disabled="dividindo || !selecionados.length" @click="dividirIgual">
            Dividir
          </button>
        </div>
      </div>
    </section>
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

.nota {
  margin: 0;
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--cor-card-sutil);
  color: var(--cor-texto-suave);
  font-size: 12px;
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

.resumo {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 16px 18px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
}
.resumo-linha {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 14px;
  color: var(--cor-texto-suave);
}
.resumo-linha strong {
  color: var(--cor-texto);
}
.resumo-linha.destaque strong {
  color: var(--acento-texto);
  font-size: 18px;
}

.lista-card {
  display: flex;
  flex-direction: column;
  padding: 4px 16px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
}
.item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  padding: 12px 0;
  border-bottom: 1px solid var(--cor-borda);
}
.item:last-child {
  border-bottom: none;
}
.item.recebido .item-valor {
  color: var(--cor-texto-suave);
  text-decoration: line-through;
}
.item-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.item-nome {
  font-size: 14px;
  font-weight: 600;
}
.item-status {
  font-size: 11px;
  font-weight: 600;
  color: var(--badge-paga-fg);
}
.item-direita {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}
.item-valor {
  font-size: 14px;
  font-weight: 600;
  margin-right: 4px;
}
.icone {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  border: none;
  background: none;
  border-radius: 8px;
  color: var(--cor-texto-suave);
  cursor: pointer;
}
.icone:hover {
  background: var(--cor-card-sutil);
  color: var(--acento-texto);
}

.editar-valor {
  display: flex;
  align-items: center;
  gap: 10px;
}
.input-valor {
  width: 110px;
  text-align: right;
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
}
.link-acao.forte {
  color: var(--acento-texto);
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}

.secao {
  margin: 0 0 4px;
  font-size: 14px;
  font-weight: 700;
}
.form-add {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.add-linha {
  display: flex;
  gap: 8px;
}
.add-linha .input:first-of-type {
  flex: 1;
}
.botao-add {
  width: 48px;
  flex-shrink: 0;
  font-size: 22px;
  padding: 0;
}

.igual {
  display: flex;
  flex-direction: column;
}
.igual-painel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
}
.dica {
  margin: 0;
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.pessoas-check {
  display: flex;
  flex-wrap: wrap;
  gap: 10px 16px;
}
.check {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  cursor: pointer;
}
.acoes {
  display: flex;
  gap: 10px;
}
.acoes .botao {
  flex: 1;
}

@media (min-width: 900px) {
  .tela {
    max-width: 640px;
  }
}
</style>
