import { describe, expect, it } from 'vitest'

// Teste de fumaça: confirma que o Vitest está configurado e rodando.
// Pode ser removido quando chegarem os testes de verdade (Fase 2).
describe('smoke', () => {
  it('o runner de testes está verde', () => {
    expect(1 + 1).toBe(2)
  })
})
