<script setup lang="ts">
useHead({ title: 'Faturas — Minhas Finanças' })

interface Cartao {
  id: number
  nome: string
  cor: string
}

type Status = 'aberta' | 'fechada' | 'paga'

interface FaturaLista {
  id: number
  mesReferencia: string
  status: Status
  totalCentavos: number
}

interface Lancamento {
  parcelaId: number
  compraId: number
  descricao: string
  tituloOriginal: string | null
  categoria: string
  numero: number
  numParcelas: number
  valorCentavos: number
  divididoCentavos: number
  aReceberCentavos: number
}

interface FaturaDetalhe {
  id: number
  mesReferencia: string
  dataFechamento: string
  dataVencimento: string
  pagaEm: string | null
  status: Status
  totalCentavos: number
  cartao: { id: number, nome: string, cor: string } | null
  lancamentos: Lancamento[]
  lancamentosArquivados: Lancamento[]
}

const { data: cartoes } = await useFetch<Cartao[]>('/api/cartoes', { default: () => [] })
// Repassa o cookie de sessão no SSR (escopado por requisição; nada de global).
const api = useRequestFetch()

const { cartaoId, definir } = useCartaoSelecionado()
// Garante que o cartão selecionado existe na lista; senão, cai no primeiro.
if (cartoes.value.length && !cartoes.value.some(c => c.id === cartaoId.value)) {
  definir(cartoes.value[0]!.id)
}

const faturas = ref<FaturaLista[]>([])
const faturaId = ref<number | null>(null)
const detalhe = ref<FaturaDetalhe | null>(null)
const erro = ref<string | null>(null)

const editandoDatas = ref(false)
const dataFechamento = ref('')
const dataVencimento = ref('')
const salvandoDatas = ref(false)

const MESES = [
  'janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho',
  'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro',
]
const MESES_CURTOS = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez']

// "2026-11" → "Novembro de 2026" (sem new Date, por fatiamento).
function nomeMes(mesRef: string): string {
  const [ano, mes] = mesRef.split('-')
  const nome = MESES[Number(mes) - 1] ?? ''
  return `${nome.charAt(0).toUpperCase()}${nome.slice(1)} de ${ano}`
}
function mesCurto(mesRef: string): string {
  const [, mes] = mesRef.split('-')
  return MESES_CURTOS[Number(mes) - 1] ?? mesRef
}
// "2026-11-25" → "25/11" (fatiamento, sem fuso).
function dataCurta(iso: string): string {
  const [, mes, dia] = iso.split('-')
  return `${dia}/${mes}`
}

const ROTULO_STATUS: Record<Status, string> = { aberta: 'Aberta', fechada: 'Fechada', paga: 'Paga' }

async function carregarFaturas(id: number) {
  faturas.value = await api<FaturaLista[]>(`/api/cartoes/${id}/faturas`)
  const aberta = faturas.value.find(f => f.status === 'aberta')
  faturaId.value = (aberta ?? faturas.value[0])?.id ?? null
}

async function carregarDetalhe(id: number) {
  editandoDatas.value = false
  detalhe.value = await api<FaturaDetalhe>(`/api/faturas/${id}`)
}

watch(cartaoId, (id) => {
  if (id != null) carregarFaturas(id)
}, { immediate: true })

watch(faturaId, (id) => {
  if (id != null) carregarDetalhe(id)
  else detalhe.value = null
})

async function recarregar() {
  if (cartaoId.value != null) await carregarFaturas(cartaoId.value)
  if (faturaId.value != null) await carregarDetalhe(faturaId.value)
}

async function definirPagamento(paga: boolean) {
  if (!detalhe.value) return
  erro.value = null
  try {
    await $fetch(`/api/faturas/${detalhe.value.id}/pagamento`, { method: 'PUT', body: { paga } })
    await recarregar()
  }
  catch (e: unknown) {
    erro.value = mensagemErro(e, 'Não foi possível atualizar o pagamento.')
  }
}

function abrirEdicaoDatas() {
  if (!detalhe.value) return
  dataFechamento.value = detalhe.value.dataFechamento
  dataVencimento.value = detalhe.value.dataVencimento
  editandoDatas.value = true
}

async function salvarDatas() {
  if (!detalhe.value) return
  erro.value = null
  salvandoDatas.value = true
  try {
    await $fetch(`/api/faturas/${detalhe.value.id}`, {
      method: 'PUT',
      body: { dataFechamento: dataFechamento.value, dataVencimento: dataVencimento.value },
    })
    editandoDatas.value = false
    await recarregar()
  }
  catch (e: unknown) {
    erro.value = mensagemErro(e, 'Não foi possível salvar as datas.')
  }
  finally {
    salvandoDatas.value = false
  }
}

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

function metaLancamento(l: Lancamento): string {
  return l.numParcelas > 1 ? `${l.categoria} · ${l.numero}/${l.numParcelas}` : l.categoria
}

const mostrarArquivados = ref(false)
</script>

<template>
  <div class="pagina">
    <div class="cabecalho">
      <h1 class="titulo">
        Faturas
      </h1>
      <NuxtLink v-if="cartoes.length" to="/importar" class="importar-link">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3v12M8 11l4 4 4-4M5 21h14" /></svg>
        Conciliação
      </NuxtLink>
    </div>

    <p v-if="!cartoes.length" class="vazio">
      Nenhum cartão ainda.
      <NuxtLink to="/cartoes" class="link">
        Cadastre um cartão
      </NuxtLink>
      para ver as faturas.
    </p>

    <template v-else>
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

      <div v-if="faturas.length" class="abas" role="tablist">
        <button
          v-for="f in faturas"
          :key="f.id"
          type="button"
          class="aba-mes"
          :class="{ ativo: faturaId === f.id }"
          :aria-selected="faturaId === f.id"
          role="tab"
          @click="faturaId = f.id"
        >
          {{ mesCurto(f.mesReferencia) }}
        </button>
      </div>

      <p v-if="erro" class="erro" role="alert">
        {{ erro }}
      </p>

      <div v-if="detalhe" class="conteudo-fatura">
        <div class="card">
          <div class="card-topo">
            <span class="card-rotulo">Fatura de {{ nomeMes(detalhe.mesReferencia) }}</span>
            <span class="badge" :class="`badge-${detalhe.status}`">{{ ROTULO_STATUS[detalhe.status] }}</span>
          </div>

          <span class="total num">{{ formatarBRL(detalhe.totalCentavos) }}</span>

          <div v-if="!editandoDatas" class="datas">
            <span>{{ detalhe.status === 'aberta' ? 'Fecha em' : 'Fechou em' }} <strong>{{ dataCurta(detalhe.dataFechamento) }}</strong></span>
            <span>Vence em <strong>{{ dataCurta(detalhe.dataVencimento) }}</strong></span>
            <button type="button" class="link-acao" @click="abrirEdicaoDatas">
              Editar datas
            </button>
          </div>

          <form v-else class="form-datas" @submit.prevent="salvarDatas">
            <div class="dois">
              <div class="campo">
                <label for="fech">Fechamento</label>
                <input id="fech" v-model="dataFechamento" type="date" class="input">
              </div>
              <div class="campo">
                <label for="venc">Vencimento</label>
                <input id="venc" v-model="dataVencimento" type="date" class="input">
              </div>
            </div>
            <div class="acoes">
              <button type="button" class="botao botao-secundario" @click="editandoDatas = false">
                Cancelar
              </button>
              <button type="submit" class="botao" :disabled="salvandoDatas">
                Salvar datas
              </button>
            </div>
          </form>

          <button
            v-if="detalhe.status !== 'paga'"
            type="button"
            class="botao botao-pagar"
            @click="definirPagamento(true)"
          >
            Marcar como paga
          </button>
          <div v-else class="pago">
            <span>Paga em {{ dataCurta(detalhe.pagaEm!) }}</span>
            <button type="button" class="link-acao" @click="definirPagamento(false)">
              Desfazer
            </button>
          </div>
        </div>

        <div class="coluna-lancamentos">
          <div v-if="detalhe.lancamentos.length" class="lista-card">
            <NuxtLink
              v-for="l in detalhe.lancamentos"
              :key="l.parcelaId"
              :to="`/lancamentos/${l.parcelaId}`"
              class="lancamento"
            >
              <div class="lancamento-textos">
                <span class="lancamento-desc">{{ l.descricao }}</span>
                <span class="lancamento-meta">{{ metaLancamento(l) }}</span>
                <span v-if="l.divididoCentavos > 0" class="selo-divisao">
                  {{ l.aReceberCentavos > 0 ? `A receber ${formatarBRL(l.aReceberCentavos)}` : 'Recebido' }}
                </span>
              </div>
              <div class="lancamento-direita">
                <span class="lancamento-valor num">{{ formatarBRL(l.valorCentavos) }}</span>
                <svg class="chevron-linha" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6" /></svg>
              </div>
            </NuxtLink>
          </div>
          <p v-else class="vazio">
            Nenhum lançamento nesta fatura.
          </p>

          <div v-if="detalhe.lancamentosArquivados.length" class="arquivados">
            <button type="button" class="arquivados-topo" :aria-expanded="mostrarArquivados" @click="mostrarArquivados = !mostrarArquivados">
              <svg class="chevron" :class="{ aberto: mostrarArquivados }" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6" /></svg>
              <span>Arquivados</span>
              <span class="arquivados-contador">{{ detalhe.lancamentosArquivados.length }}</span>
            </button>

            <div v-show="mostrarArquivados" class="lista-card lista-arquivados">
              <NuxtLink
                v-for="l in detalhe.lancamentosArquivados"
                :key="l.parcelaId"
                :to="`/lancamentos/${l.parcelaId}`"
                class="lancamento"
              >
                <div class="lancamento-textos">
                  <span class="lancamento-desc">{{ l.descricao }}</span>
                  <span class="lancamento-meta">{{ metaLancamento(l) }}</span>
                </div>
                <div class="lancamento-direita">
                  <span class="lancamento-valor num">{{ formatarBRL(l.valorCentavos) }}</span>
                  <svg class="chevron-linha" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6" /></svg>
                </div>
              </NuxtLink>
            </div>
          </div>
        </div>
      </div>
    </template>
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
.cabecalho {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}
.importar-link {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 600;
  text-decoration: none;
  color: var(--acento-texto);
  white-space: nowrap;
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}
.link {
  color: var(--acento-texto);
  font-weight: 600;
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

.conteudo-fatura {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.card-topo {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
}
.card-rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.badge {
  font-size: 12px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: 12px;
  white-space: nowrap;
}
.badge-aberta {
  background: var(--badge-aberta-bg);
  color: var(--badge-aberta-fg);
}
.badge-fechada {
  background: var(--badge-fechada-bg);
  color: var(--badge-fechada-fg);
}
.badge-paga {
  background: var(--badge-paga-bg);
  color: var(--badge-paga-fg);
}

.total {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.datas {
  display: flex;
  align-items: center;
  gap: 16px;
  font-size: 13px;
  color: var(--cor-texto-suave);
  flex-wrap: wrap;
}
.datas strong {
  color: var(--cor-texto);
}

.link-acao {
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--acento-texto);
  cursor: pointer;
}

.form-datas {
  display: flex;
  flex-direction: column;
  gap: 12px;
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

.botao-pagar {
  margin-top: 4px;
}

.pago {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: 4px;
  font-size: 13px;
  color: var(--cor-texto-suave);
}

.coluna-lancamentos {
  display: flex;
  flex-direction: column;
  gap: 16px;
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
.lancamento {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 12px 10px;
  border-radius: 12px;
  text-decoration: none;
  color: inherit;
}
.lancamento + .lancamento {
  border-top: 1px solid var(--cor-borda);
  border-top-left-radius: 0;
  border-top-right-radius: 0;
}
.lancamento:hover {
  background: var(--cor-card-sutil);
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
.selo-divisao {
  align-self: flex-start;
  margin-top: 2px;
  font-size: 11px;
  font-weight: 600;
  color: var(--acento-suave-texto);
  background: var(--acento-suave);
  padding: 2px 8px;
  border-radius: 10px;
}
.lancamento-direita {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.lancamento-valor {
  font-size: 14px;
  font-weight: 600;
}
.chevron-linha {
  color: var(--cor-texto-fraco);
  flex-shrink: 0;
}

.arquivados {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.arquivados-topo {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 0;
  background: none;
  border: none;
  font: inherit;
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  cursor: pointer;
}
.chevron {
  transition: transform 0.15s ease;
}
.chevron.aberto {
  transform: rotate(90deg);
}
.arquivados-contador {
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 10px;
  background: var(--cor-card-sutil);
  border: 1px solid var(--cor-borda);
  font-size: 11px;
}
.lista-arquivados .lancamento-desc,
.lista-arquivados .lancamento-valor {
  color: var(--cor-texto-suave);
}

/* Desktop: resumo da fatura e lançamentos lado a lado. */
@media (min-width: 900px) {
  .conteudo-fatura {
    display: grid;
    grid-template-columns: minmax(300px, 360px) 1fr;
    gap: 24px;
    align-items: start;
  }
  .card {
    position: sticky;
    top: 36px;
  }
}
</style>
