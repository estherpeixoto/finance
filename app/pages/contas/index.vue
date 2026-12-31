<script setup lang="ts">
useHead({ title: 'Contas da casa — Minhas Finanças' })

type Status = 'a vencer' | 'vencida' | 'paga'

interface ContaDoMes {
  id: number
  contaFixaId: number
  descricao: string
  categoria: string | null
  diaVencimento: number
  mesReferencia: string
  dataVencimento: string
  valorCentavos: number
  pagaEm: string | null
  status: Status
  divididoCentavos: number
  aReceberCentavos: number
  suaParteCentavos: number
}

interface RespostaMes {
  mes: string
  contas: ContaDoMes[]
  totalCentavos: number
  pagoCentavos: number
  faltaCentavos: number
  aReceberCentavos: number
}

interface Categoria { id: number, nome: string }

const MESES = [
  'janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho',
  'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro',
]
const MESES_CURTOS = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez']
const ROTULO_STATUS: Record<Status, string> = { 'a vencer': 'A vencer', 'vencida': 'Vencida', 'paga': 'Paga' }

function mesAtualSP(): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: 'America/Sao_Paulo' }).format(new Date()).slice(0, 7)
}
function addMeses(mesRef: string, n: number): string {
  const [ano, mes] = mesRef.split('-').map(Number) as [number, number]
  const idx = ano * 12 + (mes - 1) + n
  return `${Math.floor(idx / 12)}-${String((idx % 12) + 1).padStart(2, '0')}`
}
function nomeMes(mesRef: string): string {
  const [ano, mes] = mesRef.split('-')
  const nome = MESES[Number(mes) - 1] ?? ''
  return `${nome.charAt(0).toUpperCase()}${nome.slice(1)} de ${ano}`
}
function mesCurto(mesRef: string): string {
  const [, mes] = mesRef.split('-')
  return MESES_CURTOS[Number(mes) - 1] ?? mesRef
}
function dataCurta(iso: string): string {
  const [, mes, dia] = iso.split('-')
  return `${dia}/${mes}`
}

const abas = [-1, 0, 1, 2].map(n => addMeses(mesAtualSP(), n))
// `useState` (não `ref`) para o mês sobreviver à ida à tela de dividir e à volta:
// com `ref`, fechar o modal de divisão remontava a página e voltava ao mês atual.
const mesSelecionado = useState<string>('contasMesSelecionado', () => mesAtualSP())

const { data: categorias } = await useFetch<Categoria[]>('/api/categorias', { default: () => [] })
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

const dados = ref<RespostaMes | null>(null)
const erro = ref<string | null>(null)

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function carregar() {
  dados.value = await api<RespostaMes>('/api/contas', { query: { mes: mesSelecionado.value } })
}
watch(mesSelecionado, carregar, { immediate: true })

// Marcar/desmarcar paga.
async function definirPagamento(c: ContaDoMes) {
  erro.value = null
  try {
    await $fetch(`/api/contas-mensais/${c.id}/pagamento`, { method: 'PUT', body: { paga: !c.pagaEm } })
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível atualizar o pagamento.')
  }
}

// Editar o valor do mês.
const editandoId = ref<number | null>(null)
const valorEditado = ref('')
function abrirEdicao(c: ContaDoMes) {
  editandoId.value = c.id
  valorEditado.value = (c.valorCentavos / 100).toFixed(2).replace('.', ',')
}
async function salvarValor(c: ContaDoMes) {
  const valorCentavos = parseBRL(valorEditado.value)
  if (valorCentavos <= 0) return
  erro.value = null
  try {
    await $fetch(`/api/contas-mensais/${c.id}`, { method: 'PUT', body: { valorCentavos } })
    editandoId.value = null
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível salvar o valor.')
  }
}

// Nova conta fixa (template).
const mostrarForm = ref(false)
const novaDescricao = ref('')
const novoValor = ref('')
const novoDia = ref('')
const novaCategoria = ref<number | null>(null)
const salvando = ref(false)

async function criarConta() {
  const descricao = novaDescricao.value.trim()
  const valorPadraoCentavos = parseBRL(novoValor.value)
  const diaVencimento = Number(novoDia.value)
  if (!descricao || valorPadraoCentavos <= 0 || !Number.isInteger(diaVencimento) || diaVencimento < 1 || diaVencimento > 31) {
    erro.value = 'Preencha descrição, valor e um dia de vencimento (1–31).'
    return
  }
  erro.value = null
  salvando.value = true
  try {
    await $fetch('/api/contas-fixas', {
      method: 'POST',
      body: { descricao, valorPadraoCentavos, diaVencimento, categoriaId: novaCategoria.value },
    })
    novaDescricao.value = ''
    novoValor.value = ''
    novoDia.value = ''
    novaCategoria.value = null
    mostrarForm.value = false
    await carregar()
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível criar a conta.')
  }
  finally {
    salvando.value = false
  }
}

function meta(c: ContaDoMes): string {
  const venc = c.status === 'vencida' ? `venceu ${dataCurta(c.dataVencimento)}` : `vence ${dataCurta(c.dataVencimento)}`
  return c.categoria ? `${c.categoria} · ${venc}` : venc
}
</script>

<template>
  <div class="pagina">
    <div class="cabecalho">
      <h1 class="titulo">
        Contas da casa
      </h1>
      <div class="cabecalho-acoes">
        <NuxtLink to="/contas/importar" class="novo-botao" aria-label="Importar contas por CSV">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3v12m0 0l-4-4m4 4l4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" /></svg>
          Importar
        </NuxtLink>
        <button type="button" class="novo-botao" @click="mostrarForm = !mostrarForm">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
          Nova conta
        </button>
      </div>
    </div>

    <form v-if="mostrarForm" class="form-nova" @submit.prevent="criarConta">
      <div class="campo">
        <label for="desc">Descrição</label>
        <input id="desc" v-model="novaDescricao" class="input" placeholder="Ex.: Aluguel" autocomplete="off">
      </div>
      <div class="dois">
        <div class="campo">
          <label for="valor">Valor</label>
          <input id="valor" v-model="novoValor" inputmode="decimal" class="input" placeholder="0,00">
        </div>
        <div class="campo">
          <label for="dia">Dia do vencimento</label>
          <input id="dia" v-model="novoDia" inputmode="numeric" class="input" placeholder="1–31">
        </div>
      </div>
      <div class="campo">
        <label for="cat">Categoria (opcional)</label>
        <select id="cat" v-model="novaCategoria" class="input">
          <option :value="null">
            Sem categoria
          </option>
          <option v-for="cat in categorias" :key="cat.id" :value="cat.id">
            {{ cat.nome }}
          </option>
        </select>
      </div>
      <div class="acoes">
        <button type="button" class="botao botao-secundario" @click="mostrarForm = false">
          Cancelar
        </button>
        <button type="submit" class="botao" :disabled="salvando">
          Adicionar
        </button>
      </div>
    </form>

    <div class="abas" role="tablist">
      <button
        v-for="m in abas"
        :key="m"
        type="button"
        class="aba-mes"
        :class="{ ativo: mesSelecionado === m }"
        :aria-selected="mesSelecionado === m"
        role="tab"
        @click="mesSelecionado = m"
      >
        {{ mesCurto(m) }}
      </button>
    </div>

    <p v-if="erro" class="erro" role="alert">
      {{ erro }}
    </p>

    <template v-if="dados">
      <div class="card">
        <span class="card-rotulo">Contas de {{ nomeMes(dados.mes) }}</span>
        <span class="total num">{{ formatarBRL(dados.totalCentavos) }}</span>
        <div class="resumo-linha">
          <span>Pago <strong class="num">{{ formatarBRL(dados.pagoCentavos) }}</strong></span>
          <span>Falta <strong class="num">{{ formatarBRL(dados.faltaCentavos) }}</strong></span>
          <span v-if="dados.aReceberCentavos > 0">A receber <strong class="num">{{ formatarBRL(dados.aReceberCentavos) }}</strong></span>
        </div>
      </div>

      <div v-if="dados.contas.length" class="lista-card">
        <div v-for="c in dados.contas" :key="c.id" class="conta" :class="{ paga: c.status === 'paga' }">
          <button
            type="button"
            class="check"
            :class="{ marcado: c.status === 'paga' }"
            :aria-pressed="c.status === 'paga'"
            :aria-label="c.status === 'paga' ? `Desmarcar ${c.descricao} como paga` : `Marcar ${c.descricao} como paga`"
            @click="definirPagamento(c)"
          >
            <svg v-if="c.status === 'paga'" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6L9 17l-5-5" /></svg>
          </button>

          <div class="conta-textos">
            <span class="conta-desc">{{ c.descricao }}</span>
            <span class="conta-meta" :class="{ 'conta-meta-vencida': c.status === 'vencida' }">{{ meta(c) }}</span>
            <span v-if="c.divididoCentavos > 0" class="conta-split">
              sua parte {{ formatarBRL(c.suaParteCentavos) }} · a receber {{ formatarBRL(c.aReceberCentavos) }}
            </span>
          </div>

          <form v-if="editandoId === c.id" class="editar-valor" @submit.prevent="salvarValor(c)">
            <input v-model="valorEditado" inputmode="decimal" class="input input-valor" aria-label="Valor">
            <button type="submit" class="link-acao forte">
              Salvar
            </button>
            <button type="button" class="link-acao" @click="editandoId = null">
              Cancelar
            </button>
          </form>

          <div v-else class="conta-direita">
            <span class="badge" :class="`badge-${c.status.replace(' ', '-')}`">{{ ROTULO_STATUS[c.status] }}</span>
            <span class="conta-valor num">{{ formatarBRL(c.valorCentavos) }}</span>
            <NuxtLink :to="`/contas/${c.id}/dividir`" class="icone" aria-label="Dividir conta">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="9" cy="8" r="3" /><path d="M3 20a6 6 0 0 1 12 0" /><path d="M16 6a3 3 0 0 1 0 6M21 20a6 6 0 0 0-3.5-5.5" /></svg>
            </NuxtLink>
            <button type="button" class="icone" aria-label="Editar valor" @click="abrirEdicao(c)">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z" /></svg>
            </button>
          </div>
        </div>
      </div>
      <p v-else class="vazio">
        Nenhuma conta fixa ainda. Use “Nova conta” para cadastrar (aluguel, luz, internet…).
      </p>
    </template>
  </div>
</template>

<style scoped>
.pagina {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.cabecalho {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}
.titulo {
  margin: 0;
  font-size: 22px;
  font-weight: 700;
}
.cabecalho-acoes {
  display: flex;
  gap: 8px;
  flex-shrink: 0;
}
.novo-botao {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 40px;
  padding: 0 14px;
  border-radius: 20px;
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto);
  cursor: pointer;
  white-space: nowrap;
  text-decoration: none;
}

.form-nova {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.campo {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.campo label {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.input {
  height: 48px;
  padding: 0 14px;
  border-radius: var(--raio-input);
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 15px;
  color: var(--cor-texto);
}
.dois {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.acoes {
  display: flex;
  gap: 10px;
}
.acoes .botao {
  flex: 1;
}

.abas {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  padding-bottom: 2px;
}
.aba-mes {
  flex-shrink: 0;
  height: 36px;
  padding: 0 14px;
  border-radius: 18px;
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  cursor: pointer;
  text-transform: capitalize;
}
.aba-mes.ativo {
  background: var(--cor-texto);
  border-color: var(--cor-texto);
  color: var(--cor-fundo);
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

.card {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.card-rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.total {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.5px;
}
.resumo-linha {
  display: flex;
  gap: 20px;
  font-size: 13px;
  color: var(--cor-texto-suave);
}
.resumo-linha strong {
  color: var(--cor-texto);
}

.lista-card {
  display: flex;
  flex-direction: column;
  padding: 6px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.conta {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 10px;
}
.conta + .conta {
  border-top: 1px solid var(--cor-borda);
}
.conta.paga .conta-valor {
  color: var(--cor-texto-suave);
}
.check {
  flex-shrink: 0;
  width: 28px;
  height: 28px;
  border-radius: 14px;
  border: 1.5px solid var(--cor-borda-input);
  background: var(--cor-card);
  color: transparent;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}
.check.marcado {
  background: var(--acento);
  border-color: var(--acento);
  color: #fff;
}
.conta-textos {
  flex-grow: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.conta-desc {
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.conta-meta {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.conta-meta-vencida {
  color: var(--badge-vencida-fg);
  font-weight: 600;
}
.conta-split {
  font-size: 12px;
  color: var(--acento-texto);
}
.conta-direita {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}
.badge {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  border-radius: 11px;
  white-space: nowrap;
}
.badge-a-vencer {
  background: var(--cor-card-sutil);
  color: var(--cor-texto-suave);
}
.badge-vencida {
  background: var(--badge-vencida-bg);
  color: var(--badge-vencida-fg);
}
.badge-paga {
  background: var(--badge-paga-bg);
  color: var(--badge-paga-fg);
}
.conta-valor {
  font-size: 14px;
  font-weight: 600;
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
  text-decoration: none;
}
.icone:hover {
  background: var(--cor-card-sutil);
  color: var(--acento-texto);
}
.editar-valor {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-shrink: 0;
}
.input-valor {
  width: 110px;
  height: 40px;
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

@media (min-width: 900px) {
  .pagina {
    max-width: 640px;
  }
}
</style>
