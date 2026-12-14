// Tipos compartilhados pelos parsers de importação (um por banco).

export interface LinhaImportada {
  tituloOriginal: string // texto imutável do extrato (o vínculo de deduplicação)
  tituloBase: string // título sem o sufixo de parcela (nome fantasia inicial)
  dataCompra: string // YYYY-MM-DD
  valorCentavos: number
  parcelaAtual: number
  parcelaTotal: number
}

export interface ResultadoParse {
  linhas: LinhaImportada[]
  ignoradas: number
  // Alguns bancos trazem o vencimento no próprio arquivo (ex.: Itaú); null quando não.
  vencimentoDetectado?: string | null // YYYY-MM-DD
}
