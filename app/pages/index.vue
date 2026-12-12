<template>
  <div class="stub">
    <h1>Início</h1>
    <p>Em breve — a tela inicial chega na Fase 7.</p>
    <NuxtLink to="/lancamentos/novo" class="botao-link">Novo lançamento</NuxtLink>
    <NuxtLink to="/cartoes" class="botao-link">Ir para Cartões</NuxtLink>
  </div>
</template>

<script setup lang="ts">
useHead({ title: 'Início — Minhas Finanças' })
</script>

<style scoped>
.stub {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
h1 {
  margin: 0;
  font-size: 22px;
  font-weight: 700;
}
p {
  margin: 0;
  color: var(--cor-texto-suave);
  font-size: 14px;
}
.botao-link {
  align-self: flex-start;
  text-decoration: none;
  font-weight: 600;
}
</style>
