<script setup lang="ts">
const { usuario, sair } = useAuth()

// Itens de navegação compartilhados pela sidebar (desktop) e pela barra (mobile). O item
// "Usuários" só aparece para admin (a rotina de cadastro é restrita).
type ItemNav = { to: string, rotulo: string, icone: 'inicio' | 'faturas' | 'contas' | 'cartoes' | 'pessoas' | 'usuarios' }
const itens = computed<ItemNav[]>(() => {
  const base: ItemNav[] = [
    { to: '/', rotulo: 'Início', icone: 'inicio' },
    { to: '/faturas', rotulo: 'Faturas', icone: 'faturas' },
    { to: '/contas', rotulo: 'Contas', icone: 'contas' },
    { to: '/cartoes', rotulo: 'Cartões', icone: 'cartoes' },
    { to: '/pessoas', rotulo: 'Pessoas', icone: 'pessoas' },
  ]
  if (usuario.value?.admin) base.push({ to: '/usuarios', rotulo: 'Usuários', icone: 'usuarios' })
  return base
})
</script>

<template>
  <div class="app">
    <!-- Desktop: navegação lateral fixa -->
    <aside class="sidebar">
      <div class="marca">
        <span class="marca-ponto" />
        Minhas Finanças
      </div>
      <nav class="sidebar-nav">
        <NuxtLink v-for="i in itens" :key="i.to" :to="i.to" class="side-item">
          <NavIcone :nome="i.icone" />
          {{ i.rotulo }}
        </NuxtLink>
      </nav>
      <NuxtLink to="/lancamentos/novo" class="novo-lateral">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
        Novo lançamento
      </NuxtLink>
      <button type="button" class="sair-lateral" @click="sair">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9" /></svg>
        Sair
      </button>
    </aside>

    <div class="coluna">
      <main class="conteudo">
        <slot />
      </main>
    </div>

    <!-- Mobile: FAB + barra inferior -->
    <NuxtLink to="/lancamentos/novo" class="fab" aria-label="Novo lançamento">
      <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
    </NuxtLink>

    <nav class="barra">
      <div class="barra-inner" :style="{ gridTemplateColumns: `repeat(${itens.length + 1}, 1fr)` }">
        <NuxtLink v-for="i in itens" :key="i.to" :to="i.to" class="aba">
          <NavIcone :nome="i.icone" />
          {{ i.rotulo }}
        </NuxtLink>
        <button type="button" class="aba aba-sair" @click="sair">
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9" /></svg>
          Sair
        </button>
      </div>
    </nav>
  </div>
</template>

<style scoped>
.app {
  min-height: 100dvh;
  display: flex;
  max-width: calc(var(--largura-sidebar) + var(--largura-conteudo));
  margin: 0 auto;
}

/* ---------- Conteúdo ---------- */
.coluna {
  flex: 1;
  min-width: 0;
  display: flex;
  justify-content: center;
}
.conteudo {
  width: 100%;
  max-width: var(--largura-coluna);
  padding: 24px 20px calc(var(--altura-nav) + 88px);
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
}

/* ---------- Sidebar (desktop) ---------- */
.sidebar {
  display: none;
}
.marca {
  display: flex;
  align-items: center;
  gap: var(--s-2);
  font-size: 16px;
  font-weight: 700;
  padding: 4px 12px 20px;
}
.marca-ponto {
  width: 12px;
  height: 12px;
  border-radius: 4px;
  background: var(--acento);
}
.sidebar-nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.side-item {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 44px;
  padding: 0 12px;
  border-radius: 10px;
  font-size: 14px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  text-decoration: none;
}
.side-item:hover {
  background: var(--cor-card-sutil);
  color: var(--cor-texto);
}
.side-item.router-link-exact-active {
  background: var(--acento-suave);
  color: var(--acento-suave-texto);
}
.novo-lateral {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 46px;
  margin-top: 16px;
  border-radius: var(--raio-botao);
  background: var(--acento);
  color: #fff;
  font-size: 14px;
  font-weight: 700;
  text-decoration: none;
}
.novo-lateral:hover {
  background: var(--acento-escuro);
  color: #fff;
}
.sair-lateral {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 44px;
  margin-top: auto;
  padding: 0 12px;
  border: 0;
  background: none;
  border-radius: 10px;
  font: inherit;
  font-size: 14px;
  font-weight: 600;
  color: var(--cor-texto-suave);
  cursor: pointer;
  text-align: left;
}
.sair-lateral:hover {
  background: var(--cor-card-sutil);
  color: var(--cor-texto);
}

/* ---------- FAB + barra (mobile) ---------- */
.fab {
  position: fixed;
  bottom: calc(var(--altura-nav) + 16px);
  right: max(20px, calc(50% - var(--largura-coluna) / 2 + 16px));
  width: 56px;
  height: 56px;
  border-radius: 50%;
  background: var(--acento);
  color: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  text-decoration: none;
  box-shadow: var(--sombra-flutuante);
  z-index: 20;
}
.fab:hover {
  background: var(--acento-escuro);
  color: #fff;
}

.barra {
  position: fixed;
  bottom: 0;
  left: 0;
  right: 0;
  height: var(--altura-nav);
  background: var(--cor-card);
  border-top: 1px solid var(--cor-borda);
  z-index: 10;
}
.barra-inner {
  max-width: var(--largura-coluna);
  height: 100%;
  margin: 0 auto;
  display: grid;
  grid-template-columns: repeat(6, 1fr);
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
.aba-sair {
  border: 0;
  background: none;
  font-family: inherit;
  cursor: pointer;
}
.aba.router-link-exact-active {
  color: var(--acento-texto);
  font-weight: 600;
}

/* ---------- Desktop ---------- */
@media (min-width: 900px) {
  .sidebar {
    display: flex;
    flex-direction: column;
    width: var(--largura-sidebar);
    flex-shrink: 0;
    padding: 28px 16px;
    position: sticky;
    top: 0;
    align-self: flex-start;
    height: 100dvh;
    border-right: 1px solid var(--cor-borda);
  }
  .conteudo {
    max-width: var(--largura-conteudo);
    padding: 36px 40px 56px;
    gap: var(--s-5);
  }
  .fab,
  .barra {
    display: none;
  }
}
</style>
