<script setup lang="ts">
definePageMeta({ layout: 'cheio' })

interface ItemRelatorio {
  origem: 'cartao' | 'conta'
  descricao: string
  cartao: string | null
  mesReferencia: string
  numero: number | null
  numParcelas: number | null
  valorCentavos: number
}
interface GrupoRelatorio {
  mesReferencia: string
  itens: ItemRelatorio[]
  subtotalCentavos: number
}
interface Relatorio {
  pessoaId: number
  pessoa: string
  totalCentavos: number
  grupos: GrupoRelatorio[]
}

const route = useRoute()
const id = Number(route.params.id)

const { data: relatorio } = await useFetch<Relatorio>(`/api/pessoas/${id}/lancamentos`)
useHead({ title: () => `${relatorio.value?.pessoa ?? 'Pessoa'} — Minhas Finanças` })

const MESES = [
  'Janeiro', 'Fevereiro', 'Março', 'Abril', 'Maio', 'Junho',
  'Julho', 'Agosto', 'Setembro', 'Outubro', 'Novembro', 'Dezembro',
]
function nomeMes(mesRef: string): string {
  const [ano, mes] = mesRef.split('-')
  return `${MESES[Number(mes) - 1] ?? ''} de ${ano}`
}
function detalheItem(i: ItemRelatorio): string {
  if (i.origem === 'conta') return 'Conta da casa'
  const parcela = i.numParcelas && i.numParcelas > 1 ? ` · parcela ${i.numero}/${i.numParcelas}` : ''
  return `${i.cartao ?? 'Cartão'}${parcela}`
}
function dataHojeBR(): string {
  return new Intl.DateTimeFormat('pt-BR', { timeZone: 'America/Sao_Paulo' }).format(new Date())
}
function slug(texto: string): string {
  return texto.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'pessoa'
}

const temItens = computed(() => (relatorio.value?.grupos.length ?? 0) > 0)

const compartilhando = ref(false)
const erro = ref<string | null>(null)

async function exportar() {
  const r = relatorio.value
  if (!r || !temItens.value || compartilhando.value) return
  erro.value = null
  compartilhando.value = true
  try {
    await compartilharRelatorioImagem(
      {
        titulo: 'Acerto de contas',
        pessoa: r.pessoa,
        data: dataHojeBR(),
        secoes: r.grupos.map(g => ({
          rotulo: nomeMes(g.mesReferencia),
          linhas: g.itens.map(i => ({
            titulo: i.descricao,
            detalhe: detalheItem(i),
            valor: formatarBRL(i.valorCentavos),
          })),
        })),
        // A imagem é lida pela pessoa que deve — do ponto de vista dela, é "a pagar".
        totalRotulo: 'Total a pagar',
        totalValor: formatarBRL(r.totalCentavos),
      },
      `acerto-${slug(r.pessoa)}`,
    )
  }
  catch {
    erro.value = 'Não foi possível gerar a imagem.'
  }
  finally {
    compartilhando.value = false
  }
}
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/pessoas" class="fechar" aria-label="Voltar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        {{ relatorio?.pessoa }}
      </h1>
      <span class="espacador" />
    </header>

    <template v-if="relatorio">
      <div class="resumo">
        <span class="resumo-rotulo">Total a receber</span>
        <strong class="resumo-valor num">{{ formatarBRL(relatorio.totalCentavos) }}</strong>
      </div>

      <p v-if="erro" class="erro" role="alert">
        {{ erro }}
      </p>

      <template v-if="temItens">
        <section v-for="g in relatorio.grupos" :key="g.mesReferencia" class="grupo">
          <div class="grupo-cabecalho">
            <span class="grupo-mes">{{ nomeMes(g.mesReferencia) }}</span>
            <span class="grupo-subtotal num">{{ formatarBRL(g.subtotalCentavos) }}</span>
          </div>
          <div class="lista-card">
            <div v-for="(i, idx) in g.itens" :key="idx" class="item">
              <div class="item-textos">
                <span class="item-desc">{{ i.descricao }}</span>
                <span class="item-meta">{{ detalheItem(i) }}</span>
              </div>
              <span class="item-valor num">{{ formatarBRL(i.valorCentavos) }}</span>
            </div>
          </div>
        </section>

        <button type="button" class="botao exportar" :disabled="compartilhando" @click="exportar">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12v7a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-7M16 6l-4-4-4 4M12 2v14" /></svg>
          {{ compartilhando ? 'Gerando imagem…' : 'Compartilhar como imagem' }}
        </button>
      </template>

      <p v-else class="vazio">
        {{ relatorio.pessoa }} está em dia — nenhum valor em aberto.
      </p>
    </template>

    <p v-else class="vazio">
      Não foi possível carregar o relatório desta pessoa.
    </p>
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
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.espacador {
  width: 40px;
}

.resumo {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.resumo-rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.resumo-valor {
  font-size: 32px;
  font-weight: 700;
  letter-spacing: -0.5px;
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

.grupo {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.grupo-cabecalho {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  padding: 0 4px;
}
.grupo-mes {
  font-size: 13px;
  font-weight: 700;
  color: var(--cor-texto-suave);
  text-transform: uppercase;
  letter-spacing: 0.4px;
}
.grupo-subtotal {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}

.lista-card {
  display: flex;
  flex-direction: column;
  padding: 6px 14px;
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
  padding: 12px 0;
  border-bottom: 1px solid var(--cor-borda);
}
.item:last-child {
  border-bottom: none;
}
.item-textos {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.item-desc {
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.item-meta {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.item-valor {
  font-size: 14px;
  font-weight: 600;
  flex-shrink: 0;
}

.exportar {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  margin-top: 4px;
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}

@media (min-width: 900px) {
  .tela {
    max-width: 560px;
    margin: 0 auto;
    width: 100%;
  }
}
</style>
