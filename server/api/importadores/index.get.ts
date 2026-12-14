import { importadores } from '../../utils/importadores'

// Lista os bancos suportados na importação (para o <select> de origem).
// `binario` diz ao cliente para ler o arquivo em base64 (xlsx) em vez de texto (CSV).
export default defineEventHandler(() => {
  return Object.entries(importadores).map(([id, imp]) => ({
    id,
    nome: imp.nome,
    binario: imp.binario ?? false,
  }))
})
