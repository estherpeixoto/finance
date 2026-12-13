import { useDb } from '../../db'
import { totaisPorPessoa } from '../../utils/divisao'

// Pessoas com o total que devem (divisões em aberto), maior primeiro.
export default defineEventHandler(() => {
  return totaisPorPessoa(useDb())
})
