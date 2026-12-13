// Cartão selecionado, compartilhado entre as telas e lembrado entre sessões.
// `useState` dá o estado reativo partilhado (SSR-safe); no cliente, hidrata de
// localStorage e persiste a cada mudança.
const CHAVE = 'cartaoSelecionado'

export function useCartaoSelecionado() {
  const cartaoId = useState<number | null>(CHAVE, () => null)

  // Hidrata uma única vez no cliente (quando ainda não há valor).
  if (import.meta.client && cartaoId.value === null) {
    try {
      const salvo = localStorage.getItem(CHAVE)
      if (salvo !== null) cartaoId.value = Number(salvo)
    }
    catch {
      // localStorage pode estar indisponível (privado/bloqueado) — ignora.
    }
  }

  function definir(id: number | null) {
    cartaoId.value = id
    if (import.meta.client) {
      try {
        if (id === null) localStorage.removeItem(CHAVE)
        else localStorage.setItem(CHAVE, String(id))
      }
      catch {
        // ignora falha de persistência
      }
    }
  }

  return { cartaoId, definir }
}
