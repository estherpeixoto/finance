<script setup lang="ts">
useHead({ title: 'Início — Minhas Finanças' })

interface Cartao {
  id: number
  nome: string
  cor: string
}

type Status = 'aberta' | 'fechada' | 'paga'

interface Lancamento {
  compraId: number
  descricao: string
  categoria: string
  numParcelas: number
  valorTotalCentavos: number
}

interface Resumo {
  cartao: { id: number, nome: string, cor: string, limiteCentavos: number }
  faturaAberta: {
    id: number
    mesReferencia: string
    dataFechamento: string
    dataVencimento: string
    status: Status
    totalCentavos: number
  }
  limiteDisponivelCentavos: number
  comprometidoFuturoCentavos: number
  proximasFaturas: { id: number, mesReferencia: string, totalCentavos: number }[]
  ultimosLancamentos: Lancamento[]
}

const { data: cartoes } = await useFetch<Cartao[]>('/api/cartoes', { default: () => [] })
const { cartaoId, definir } = useCartaoSelecionado()
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

// Garante que o cartão selecionado existe na lista; senão, cai no primeiro.
function normalizarSelecao() {
  if (!cartoes.value.length) return
  const existe = cartoes.value.some(c => c.id === cartaoId.value)
  if (!existe) definir(cartoes.value[0]!.id)
}
normalizarSelecao()

const resumo = ref<Resumo | null>(null)
const menuAberto = ref(false)

const cartaoAtual = computed(() => cartoes.value.find(c => c.id === cartaoId.value) ?? null)

const MESES_CURTOS = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez']
const MESES = [
  'Janeiro', 'Fevereiro', 'Março', 'Abril', 'Maio', 'Junho',
  'Julho', 'Agosto', 'Setembro', 'Outubro', 'Novembro', 'Dezembro',
]
function mesCurto(mesRef: string): string {
  return MESES_CURTOS[Number(mesRef.split('-')[1]) - 1] ?? mesRef
}
function nomeMes(mesRef: string): string {
  return MESES[Number(mesRef.split('-')[1]) - 1] ?? mesRef
}
function dataCurta(iso: string): string {
  const [, mes, dia] = iso.split('-')
  return `${dia}/${mes}`
}
function metaLancamento(l: Lancamento): string {
  return l.numParcelas > 1 ? `${l.categoria} · ${l.numParcelas}x` : l.categoria
}

const ROTULO_STATUS: Record<Status, string> = { aberta: 'Aberta', fechada: 'Fechada', paga: 'Paga' }

const percentualDisponivel = computed(() => {
  if (!resumo.value) return 0
  const { limiteDisponivelCentavos, cartao } = resumo.value
  if (cartao.limiteCentavos <= 0) return 0
  const pct = (limiteDisponivelCentavos / cartao.limiteCentavos) * 100
  return Math.max(0, Math.min(100, pct))
})

async function carregarResumo(id: number) {
  resumo.value = await api<Resumo>(`/api/cartoes/${id}/resumo`)
}

watch(cartaoId, (id) => {
  if (id != null) carregarResumo(id)
  else resumo.value = null
}, { immediate: true })

function escolher(id: number) {
  definir(id)
  menuAberto.value = false
}
</script>

<template>
  <div class="home">
    <header class="cabecalho">
      <div class="saudacao">
        <span class="ola">Olá</span>
        <h1 class="app-titulo">
          Minhas Finanças
        </h1>
      </div>

      <div v-if="cartaoAtual" class="seletor">
        <button
          type="button"
          class="seletor-botao"
          :aria-expanded="menuAberto"
          aria-haspopup="listbox"
          @click="menuAberto = !menuAberto"
        >
          <span class="bolinha" :style="{ background: cartaoAtual.cor }" />
          {{ cartaoAtual.nome }}
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
        </button>
        <ul v-if="menuAberto && cartoes.length > 1" class="menu" role="listbox">
          <li v-for="c in cartoes" :key="c.id">
            <button
              type="button"
              class="menu-item"
              :class="{ ativo: c.id === cartaoId }"
              role="option"
              :aria-selected="c.id === cartaoId"
              @click="escolher(c.id)"
            >
              <span class="bolinha" :style="{ background: c.cor }" />
              {{ c.nome }}
            </button>
          </li>
        </ul>
      </div>
    </header>

    <div v-if="!cartoes.length" class="sem-cartao">
      <p>Você ainda não tem cartões.</p>
      <NuxtLink to="/cartoes" class="botao-link">
        Cadastrar cartão
      </NuxtLink>
    </div>

    <div v-else-if="resumo" class="grade">
      <div class="coluna-a">
        <NuxtLink to="/faturas" class="fatura-card">
          <div class="fatura-topo">
            <span class="fatura-rotulo">Fatura aberta · {{ nomeMes(resumo.faturaAberta.mesReferencia) }}</span>
            <span class="badge">{{ ROTULO_STATUS[resumo.faturaAberta.status] }}</span>
          </div>
          <span class="fatura-total num">{{ formatarBRL(resumo.faturaAberta.totalCentavos) }}</span>
          <div class="fatura-datas">
            <span>Fecha em <strong>{{ dataCurta(resumo.faturaAberta.dataFechamento) }}</strong></span>
            <span>Vence em <strong>{{ dataCurta(resumo.faturaAberta.dataVencimento) }}</strong></span>
          </div>
        </NuxtLink>

        <div class="limite-card">
          <div class="limite-linha">
            <span class="limite-rotulo">Limite disponível</span>
            <span class="limite-valor num">
              {{ formatarBRL(resumo.limiteDisponivelCentavos) }} de {{ formatarBRL(resumo.cartao.limiteCentavos) }}
            </span>
          </div>
          <div class="barra">
            <div class="barra-preenchida" :style="{ width: `${percentualDisponivel}%` }" />
          </div>
          <span v-if="resumo.comprometidoFuturoCentavos > 0" class="limite-nota">
            Inclui {{ formatarBRL(resumo.comprometidoFuturoCentavos) }} em parcelas futuras
          </span>
        </div>
      </div>

      <div class="coluna-b">
        <section v-if="resumo.proximasFaturas.length" class="secao">
          <h2 class="secao-titulo">
            Próximas faturas
          </h2>
          <div class="proximas">
            <div v-for="f in resumo.proximasFaturas" :key="f.id" class="proxima">
              <span class="proxima-mes">{{ mesCurto(f.mesReferencia) }}</span>
              <span class="proxima-valor num">{{ formatarBRL(f.totalCentavos) }}</span>
            </div>
          </div>
        </section>

        <section class="secao">
          <div class="secao-cabecalho">
            <h2 class="secao-titulo">
              Últimos lançamentos
            </h2>
            <NuxtLink to="/faturas" class="ver-mais">
              Ver fatura
            </NuxtLink>
          </div>
          <div v-if="resumo.ultimosLancamentos.length" class="lancamentos">
            <div v-for="l in resumo.ultimosLancamentos" :key="l.compraId" class="lancamento">
              <div class="lancamento-textos">
                <span class="lancamento-desc">{{ l.descricao }}</span>
                <span class="lancamento-meta">{{ metaLancamento(l) }}</span>
              </div>
              <span class="lancamento-valor num">{{ formatarBRL(l.valorTotalCentavos) }}</span>
            </div>
          </div>
          <p v-else class="vazio">
            Nenhum lançamento ainda.
          </p>
        </section>
      </div>
    </div>
  </div>
</template>

<style scoped>
.home {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.grade,
.coluna-a,
.coluna-b {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.cabecalho {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}
.saudacao {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.ola {
  font-size: 13px;
  color: var(--cor-texto-suave);
}
.app-titulo {
  margin: 0;
  font-size: 22px;
  font-weight: 700;
}

.seletor {
  position: relative;
}
.seletor-botao {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 44px;
  padding: 0 14px;
  border-radius: 22px;
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 14px;
  font-weight: 600;
  color: var(--cor-texto);
  cursor: pointer;
}
.bolinha {
  width: 10px;
  height: 10px;
  border-radius: 5px;
  flex-shrink: 0;
}
.menu {
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  z-index: 10;
  min-width: 180px;
  list-style: none;
  margin: 0;
  padding: 6px;
  border-radius: 14px;
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.menu-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 10px;
  border: none;
  border-radius: 10px;
  background: none;
  font: inherit;
  font-size: 14px;
  color: var(--cor-texto);
  text-align: left;
  cursor: pointer;
}
.menu-item:hover {
  background: var(--cor-card-sutil);
}
.menu-item.ativo {
  font-weight: 700;
}

.sem-cartao {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 24px 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  color: var(--cor-texto-suave);
  font-size: 14px;
}
.sem-cartao p {
  margin: 0;
}
.botao-link {
  align-self: flex-start;
  font-weight: 600;
  text-decoration: none;
}

.fatura-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--hero-bg);
  color: var(--hero-texto);
  text-decoration: none;
  box-shadow: var(--sombra-card);
}
.fatura-topo {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.fatura-rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--hero-texto-suave);
}
.badge {
  font-size: 12px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: 12px;
  background: var(--hero-badge-bg);
  color: var(--hero-badge-fg);
}
.fatura-total {
  font-size: 34px;
  font-weight: 700;
  letter-spacing: -0.5px;
}
.fatura-datas {
  display: flex;
  gap: 20px;
  font-size: 13px;
  color: var(--hero-texto-suave);
}
.fatura-datas strong {
  color: var(--hero-texto);
}

.limite-card {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 16px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.limite-linha {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  font-size: 13px;
}
.limite-rotulo {
  color: var(--cor-texto-suave);
}
.limite-valor {
  font-weight: 600;
}
.barra {
  height: 8px;
  border-radius: 4px;
  background: var(--cor-borda);
  overflow: hidden;
}
.barra-preenchida {
  height: 8px;
  background: var(--acento);
  border-radius: 4px;
}
.limite-nota {
  font-size: 12px;
  color: var(--cor-texto-suave);
}

.secao {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.secao-cabecalho {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.secao-titulo {
  margin: 0;
  font-size: 15px;
  font-weight: 700;
}
.ver-mais {
  font-size: 13px;
  font-weight: 600;
  text-decoration: none;
}

.proximas {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}
.proxima {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 12px;
  border-radius: 14px;
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
}
.proxima-mes {
  font-size: 12px;
  color: var(--cor-texto-suave);
  text-transform: capitalize;
}
.proxima-valor {
  font-size: 15px;
  font-weight: 600;
}

.lancamentos {
  display: flex;
  flex-direction: column;
}
.lancamento {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 12px 0;
  border-bottom: 1px solid var(--cor-borda);
}
.lancamento:last-child {
  border-bottom: none;
}
.lancamento-textos {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.lancamento-desc {
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.lancamento-meta {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.lancamento-valor {
  font-size: 14px;
  font-weight: 600;
  flex-shrink: 0;
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}

/* Desktop: duas colunas (destaque + listas). */
@media (min-width: 900px) {
  .grade {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 24px;
    align-items: start;
  }
}
</style>
