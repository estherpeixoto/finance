<template>
  <div class="app-frame">
    <main class="conteudo">
      <slot />
    </main>

    <nav class="nav">
      <NuxtLink to="/" class="aba">
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M3 11l9-7 9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" /></svg>
        Início
      </NuxtLink>
      <NuxtLink to="/faturas" class="aba">
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M6 3h12v18l-3-2-3 2-3-2-3 2z" /><path d="M9 8h6M9 12h6" /></svg>
        Faturas
      </NuxtLink>
      <NuxtLink to="/cartoes" class="aba">
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="2" y="5" width="20" height="14" rx="2" /><path d="M2 10h20" /></svg>
        Cartões
      </NuxtLink>
    </nav>
  </div>
</template>

<style scoped>
.app-frame {
  max-width: var(--largura-app);
  margin: 0 auto;
  min-height: 100dvh;
  background: var(--cor-fundo);
  display: flex;
  flex-direction: column;
  position: relative;
}

.conteudo {
  flex-grow: 1;
  padding: 24px 20px calc(var(--altura-nav) + 20px);
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.nav {
  position: sticky;
  bottom: 0;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  height: var(--altura-nav);
  background: #fff;
  border-top: 1px solid var(--cor-borda);
}

.aba {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  font-size: 12px;
  font-weight: 500;
  text-decoration: none;
  color: var(--cor-texto-suave);
}

.aba.router-link-exact-active {
  color: var(--acento);
  font-weight: 600;
}
</style>
