import { defineVitestConfig } from '@nuxt/test-utils/config'

// Default: ambiente `node`, suficiente para as funções puras das Fases 2–3
// (dinheiro e datas). Um teste que precise do runtime do Nuxt/DOM pode optar
// por `// @vitest-environment nuxt` no topo do arquivo.
export default defineVitestConfig({
  test: {
    environment: 'node',
    include: ['tests/**/*.{test,spec}.ts'],
  },
})
