<script setup lang="ts">
definePageMeta({ layout: 'cheio' })
useHead({ title: 'Importar contas — Minhas Finanças' })

interface LinhaPrevia {
  descricao: string
  valorPadraoCentavos: number
  diaVencimento: number
  nova: boolean
}
interface Previa {
  preview: true
  linhas: LinhaPrevia[]
  novas: number
  atualizadas: number
  total: number
}
interface Resultado {
  preview: false
  novas: number
  atualizadas: number
  total: number
}

const conteudo = ref('')
const nomeArquivo = ref('')
const previa = ref<Previa | null>(null)
const resultado = ref<Resultado | null>(null)
const erro = ref<string | null>(null)
const carregando = ref(false)

function mensagemErro(e: unknown, padrao: string): string {
  const err = e as { data?: { statusMessage?: string, message?: string } }
  return err.data?.statusMessage ?? err.data?.message ?? padrao
}

async function aoEscolherArquivo(e: Event) {
  erro.value = null
  previa.value = null
  resultado.value = null
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  nomeArquivo.value = file.name
  conteudo.value = await file.text()
}

async function previsualizar() {
  if (!conteudo.value.trim()) return
  erro.value = null
  resultado.value = null
  carregando.value = true
  try {
    previa.value = await $fetch<Previa>('/api/contas/importacao', {
      method: 'POST',
      body: { conteudo: conteudo.value },
    })
  }
  catch (e) {
    previa.value = null
    erro.value = mensagemErro(e, 'Não foi possível ler o arquivo.')
  }
  finally {
    carregando.value = false
  }
}

async function confirmar() {
  erro.value = null
  carregando.value = true
  try {
    resultado.value = await $fetch<Resultado>('/api/contas/importacao', {
      method: 'POST',
      body: { conteudo: conteudo.value, confirmar: true },
    })
    previa.value = null
  }
  catch (e) {
    erro.value = mensagemErro(e, 'Não foi possível importar.')
  }
  finally {
    carregando.value = false
  }
}

// Re-editar o conteúdo invalida a prévia.
watch(conteudo, () => {
  if (previa.value) previa.value = null
})
</script>

<template>
  <div class="tela">
    <header class="topo">
      <NuxtLink to="/contas" class="fechar" aria-label="Fechar">
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
      </NuxtLink>
      <h1 class="titulo">
        Importar contas
      </h1>
      <span class="espacador" />
    </header>

    <div v-if="resultado" class="resultado" role="status">
      <p class="resultado-titulo">
        {{ resultado.novas }} nova(s) · {{ resultado.atualizadas }} atualizada(s).
      </p>
      <p class="resultado-nota">
        O valor-padrão e o dia de vencimento das contas já existentes foram atualizados.
      </p>
      <NuxtLink to="/contas" class="botao botao-ver">
        Ver contas
      </NuxtLink>
    </div>

    <form v-else class="form" @submit.prevent="previsualizar">
      <p v-if="erro" class="erro" role="alert">
        {{ erro }}
      </p>

      <div class="campo">
        <label for="arquivo">Arquivo CSV</label>
        <input
          id="arquivo"
          type="file"
          accept=".csv,text/csv"
          class="input-file"
          @change="aoEscolherArquivo"
        >
        <span class="dica">
          Formato: <code>descricao;valor;data_vencimento</code> — ex.: <code>Aluguel;1800,00;10</code>.
          O vínculo é pela descrição: reimportar atualiza o valor e o dia.
        </span>
      </div>

      <div class="campo">
        <label for="conteudo">Conteúdo{{ nomeArquivo ? ` · ${nomeArquivo}` : '' }}</label>
        <textarea
          id="conteudo"
          v-model="conteudo"
          class="input area"
          rows="7"
          placeholder="Aluguel;1800,00;10&#10;Luz;210,00;20&#10;Internet;99,90;5"
        />
      </div>

      <button type="submit" class="botao" :disabled="!conteudo.trim() || carregando">
        {{ carregando ? 'Lendo…' : 'Pré-visualizar' }}
      </button>

      <div v-if="previa" class="previa">
        <p class="previa-resumo">
          {{ previa.novas }} nova(s), {{ previa.atualizadas }} já vinculada(s) — {{ previa.total }} no total.
        </p>
        <ul class="previa-lista">
          <li v-for="(l, i) in previa.linhas" :key="i" class="previa-item">
            <span class="previa-desc">{{ l.descricao }}</span>
            <span class="previa-meta">dia {{ l.diaVencimento }}</span>
            <span class="previa-valor num">{{ formatarBRL(l.valorPadraoCentavos) }}</span>
            <span class="tag" :class="l.nova ? 'tag-nova' : 'tag-atualiza'">{{ l.nova ? 'Nova' : 'Atualiza' }}</span>
          </li>
        </ul>
        <button type="button" class="botao" :disabled="carregando" @click="confirmar">
          {{ carregando ? 'Importando…' : `Confirmar importação (${previa.total})` }}
        </button>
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

.form {
  display: flex;
  flex-direction: column;
  gap: 18px;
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
  padding: 12px 14px;
  border-radius: var(--raio-input);
  border: 1px solid var(--cor-borda-input);
  background: var(--cor-card);
  font: inherit;
  font-size: 15px;
  color: var(--cor-texto);
}
.area {
  resize: vertical;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  line-height: 1.5;
}
.input-file {
  font: inherit;
  font-size: 14px;
  color: var(--cor-texto);
}
.dica {
  font-size: 12px;
  color: var(--cor-texto-suave);
}
.dica code {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 11px;
  background: var(--cor-card-sutil);
  padding: 1px 5px;
  border-radius: 5px;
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

.previa {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 16px;
  border-radius: var(--raio-card);
  background: var(--cor-card);
  border: 1px solid var(--cor-borda);
  box-shadow: var(--sombra-card);
}
.previa-resumo {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--cor-texto-suave);
}
.previa-lista {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
}
.previa-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 0;
}
.previa-item + .previa-item {
  border-top: 1px solid var(--cor-borda);
}
.previa-desc {
  flex-grow: 1;
  min-width: 0;
  font-size: 14px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.previa-meta {
  font-size: 12px;
  color: var(--cor-texto-suave);
  flex-shrink: 0;
}
.previa-valor {
  font-size: 14px;
  font-weight: 600;
  flex-shrink: 0;
}
.tag {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  border-radius: 11px;
  flex-shrink: 0;
}
.tag-nova {
  background: var(--badge-paga-bg);
  color: var(--badge-paga-fg);
}
.tag-atualiza {
  background: var(--cor-card-sutil);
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

@media (min-width: 900px) {
  .tela {
    max-width: 640px;
  }
}
</style>
