<template>
  <div class="stub">
    <h1>Faturas</h1>
    <p>Em breve — o detalhe das faturas chega na Fase 6.</p>
  </div>
</template>

<script setup lang="ts">
useHead({ title: 'Faturas — Minhas Finanças' })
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
</style>
