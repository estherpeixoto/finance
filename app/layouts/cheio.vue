<template>
  <div class="tela-cheia">
    <slot />
  </div>
</template>

<style scoped>
.tela-cheia {
  max-width: var(--largura-app);
  margin: 0 auto;
  min-height: 100dvh;
  background: #fff;
  display: flex;
  flex-direction: column;
}
</style>
