<template>
  <div class="moldura">
    <div class="tela-cheia">
      <slot />
    </div>
  </div>
</template>

<style scoped>
/* Fluxos focados (importar, novo, dividir, detalhe): tela cheia no mobile;
   painel central sobre o canvas no desktop. */
.moldura {
  min-height: 100dvh;
  background: var(--cor-fundo);
}
.tela-cheia {
  max-width: var(--largura-coluna);
  margin: 0 auto;
  min-height: 100dvh;
  background: var(--cor-card);
  display: flex;
  flex-direction: column;
}

@media (min-width: 900px) {
  .moldura {
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding: 48px 24px;
  }
  .tela-cheia {
    min-height: 0;
    width: 100%;
    max-width: 560px;
    border: 1px solid var(--cor-borda);
    border-radius: var(--raio-form);
    box-shadow: var(--sombra-card);
    overflow: hidden;
  }
}
</style>
