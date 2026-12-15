<script setup lang="ts">
interface Cartao {
  id: number
  nome: string
  cor: string
  limiteCentavos: number
  diaFechamento: number
  diaVencimento: number
  criadoEm: string
}

useHead({ title: 'Cartões — Minhas Finanças' })

const CORES = ['#0B6B5C', '#3B5BDB', '#C2410C', '#7C3AED', '#DB2777', '#D97706']

const { data: cartoes, refresh } = await useFetch<Cartao[]>('/api/cartoes', {
  default: () => [],
})

const editandoId = ref<number | null>(null)
const nome = ref('')
const limiteTexto = ref('')
const diaFechamento = ref('')
const diaVencimento = ref('')
const cor = ref(CORES[0]!)
const erro = ref<string | null>(null)
const salvando = ref(false)

const editando = computed(() => editandoId.value !== null)

function limpar() {
  editandoId.value = null
  nome.value = ''
  limiteTexto.value = ''
  diaFechamento.value = ''
  diaVencimento.value = ''
  cor.value = CORES[0]!
  erro.value = null
}

function editar(c: Cartao) {
  editandoId.value = c.id
  nome.value = c.nome
  limiteTexto.value = formatarBRL(c.limiteCentavos)
  diaFechamento.value = String(c.diaFechamento)
  diaVencimento.value = String(c.diaVencimento)
  cor.value = c.cor
  erro.value = null
  if (import.meta.client) window.scrollTo({ top: 0, behavior: 'smooth' })
}

async function salvar() {
  erro.value = null
  salvando.value = true
  try {
    const corpo = {
      nome: nome.value.trim(),
      cor: cor.value,
      limiteCentavos: parseBRL(limiteTexto.value),
      diaFechamento: Number(diaFechamento.value),
      diaVencimento: Number(diaVencimento.value),
    }
    if (editandoId.value !== null) {
      await $fetch(`/api/cartoes/${editandoId.value}`, { method: 'PUT', body: corpo })
    }
    else {
      await $fetch('/api/cartoes', { method: 'POST', body: corpo })
    }
    limpar()
    await refresh()
  }
  catch (e: unknown) {
    const err = e as { data?: { statusMessage?: string, message?: string } }
    erro.value = err.data?.statusMessage ?? err.data?.message ?? 'Não foi possível salvar o cartão.'
  }
  finally {
    salvando.value = false
  }
}
</script>

<template>
  <div class="pagina">
    <h1 class="titulo">
      Cartões
    </h1>

    <div class="grade-cartoes">
      <div class="lado-lista">
        <ul v-if="cartoes.length" class="lista">
          <li v-for="c in cartoes" :key="c.id">
            <button type="button" class="cartao-item" @click="editar(c)">
              <span class="cartao-info">
                <span class="bolinha" :style="{ background: c.cor }" />
                <span class="cartao-textos">
                  <span class="cartao-nome">{{ c.nome }}</span>
                  <span class="cartao-datas">Fecha dia {{ c.diaFechamento }} · Vence dia {{ c.diaVencimento }}</span>
                </span>
              </span>
              <span class="cartao-limite num">{{ formatarBRL(c.limiteCentavos) }}</span>
            </button>
          </li>
        </ul>
        <p v-else class="vazio">
          Nenhum cartão ainda. Cadastre o primeiro abaixo.
        </p>
      </div>

      <form class="form" @submit.prevent="salvar">
    <h2 class="form-titulo">
      {{ editando ? 'Editar cartão' : 'Novo cartão' }}
    </h2>

    <p v-if="erro" class="erro" role="alert">
      {{ erro }}
    </p>

    <div class="campo">
      <label for="nome">Nome</label>
      <input id="nome" v-model="nome" class="input" placeholder="Ex.: Itaú Platinum">
    </div>

    <div class="campo">
      <label for="limite">Limite</label>
      <input id="limite" v-model="limiteTexto" class="input" inputmode="decimal" placeholder="R$ 0,00">
    </div>

    <div class="dois">
      <div class="campo">
        <label for="fech">Dia do fechamento</label>
        <input id="fech" v-model="diaFechamento" class="input" inputmode="numeric" placeholder="15">
      </div>
      <div class="campo">
        <label for="venc">Dia do vencimento</label>
        <input id="venc" v-model="diaVencimento" class="input" inputmode="numeric" placeholder="25">
      </div>
    </div>

    <div class="campo">
      <span class="rotulo">Cor</span>
      <div class="cores" role="radiogroup" aria-label="Cor do cartão">
        <button
          v-for="opcao in CORES"
          :key="opcao"
          type="button"
          class="swatch"
          :class="{ ativo: cor === opcao }"
          :style="{ background: opcao }"
          :aria-label="opcao"
          :aria-pressed="cor === opcao"
          @click="cor = opcao"
        />
      </div>
    </div>

    <div class="acoes">
      <button v-if="editando" type="button" class="botao botao-secundario" @click="limpar">
        Cancelar
      </button>
      <button type="submit" class="botao" :disabled="salvando">
        {{ editando ? 'Salvar' : 'Adicionar cartão' }}
      </button>
    </div>
      </form>
    </div>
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

.lista {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cartao-item {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
  font: inherit;
  color: inherit;
  text-align: left;
  cursor: pointer;
}
.cartao-item:hover {
  border-color: var(--acento);
}

.cartao-info {
  display: flex;
  align-items: center;
  gap: 12px;
}
.bolinha {
  width: 12px;
  height: 12px;
  border-radius: 6px;
  flex-shrink: 0;
}
.cartao-textos {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.cartao-nome {
  font-size: 15px;
  font-weight: 600;
}
.cartao-datas {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.cartao-limite {
  font-size: 14px;
  font-weight: 600;
}

.vazio {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}

.form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 20px;
  border-radius: var(--raio-form);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.form-titulo {
  margin: 0;
  font-size: 16px;
  font-weight: 700;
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

.dois {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.rotulo {
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.cores {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
}
.swatch {
  width: 32px;
  height: 32px;
  border-radius: 16px;
  border: 2px solid transparent;
  cursor: pointer;
  padding: 0;
}
.swatch.ativo {
  border-color: var(--cor-texto);
  box-shadow: 0 0 0 2px var(--cor-card) inset;
}

.acoes {
  display: flex;
  gap: 10px;
}
.acoes .botao {
  flex: 1;
}

.grade-cartoes {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

/* Desktop: lista (2 colunas) à esquerda, formulário fixo à direita. */
@media (min-width: 900px) {
  .grade-cartoes {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(320px, 360px);
    gap: 24px;
    align-items: start;
  }
  .lista {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .form {
    position: sticky;
    top: 36px;
  }
}
</style>
