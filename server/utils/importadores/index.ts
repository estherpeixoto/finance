// Registro dos bancos suportados na importação de fatura.
// Adicionar um banco novo = criar o parser e registrá-lo aqui.
import type { ResultadoParse } from './tipos'
import { parseInter } from './inter'
import { parseItau } from './itau'
import { parseNubank } from './nubank'

export interface Importador {
  nome: string
  // `parse` recebe o conteúdo do arquivo: texto (CSV) ou base64 (xlsx, quando binario).
  parse: (conteudo: string) => ResultadoParse
  // true = arquivo binário (xlsx); o cliente envia o conteúdo em base64.
  binario?: boolean
}

export const importadores: Record<string, Importador> = {
  nubank: { nome: 'Nubank', parse: parseNubank },
  inter: { nome: 'Banco Inter', parse: parseInter },
  itau: { nome: 'Itaú', parse: parseItau, binario: true },
}

export function obterImportador(origem: string): Importador | null {
  return importadores[origem] ?? null
}
