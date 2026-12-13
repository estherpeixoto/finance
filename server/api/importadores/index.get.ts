import { importadores } from '../../utils/importadores'

// Lista os bancos suportados na importação de CSV (para o <select> de origem).
export default defineEventHandler(() => {
  return Object.entries(importadores).map(([id, imp]) => ({ id, nome: imp.nome }))
})
