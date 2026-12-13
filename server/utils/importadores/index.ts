// Registro dos bancos suportados na importação de fatura por CSV.
// Adicionar um banco novo = criar o parser e registrá-lo aqui.
import type { ResultadoParse } from './nubank'
import { parseNubank } from './nubank'

export interface Importador {
  nome: string
  parse: (texto: string) => ResultadoParse
}

export const importadores: Record<string, Importador> = {
  nubank: { nome: 'Nubank', parse: parseNubank },
}

export function obterImportador(origem: string): Importador | null {
  return importadores[origem] ?? null
}
