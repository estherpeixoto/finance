// Parser do CSV de fatura do Banco Inter. Puro e testável.
//
// Formato: cabeçalho `Data,Lançamento,Categoria,Tipo,Valor` (com aspas em todos os
// campos e BOM no início); linhas como
//   "11/11/2026","AMAZON BR  SAO PAULO  BRA","VESTUARIO","Parcela 2/10","R$ 191,19"
// Diferente do Nubank, a parcela vem na coluna "Tipo" ("Parcela k/n" ou "Compra à
// vista"), não no título. A data é a da compra em DD/MM/YYYY e o valor vem como
// "R$ 191,19" (ou "-R$ 894,27" em pagamentos/estornos).
//
// A linha "PAGAMENTO DE FATURA" (valor negativo) quita a fatura anterior e NÃO é um
// lançamento desta fatura: é ignorada. Estornos (outros valores negativos) entram
// normalmente. O cabeçalho e linhas sem as colunas válidas também são ignorados.
import { camposCsv, parseValorBR } from './nubank'
import type { LinhaImportada, ResultadoParse } from './tipos'

const RE_DATA_BR = /^(\d{2})\/(\d{2})\/(\d{4})$/
const RE_PARCELA = /Parcela\s+(\d+)\/(\d+)/i

/** "11/11/2026" → "2026-11-11". Fatiamento, sem Date (sem fuso). null se inválida. */
function dataBRParaIso(texto: string): string | null {
  const m = texto.trim().match(RE_DATA_BR)
  if (!m) return null
  return `${m[3]}-${m[2]}-${m[1]}`
}

export function parseInter(texto: string): ResultadoParse {
  const linhas: LinhaImportada[] = []
  let ignoradas = 0

  for (const bruta of texto.split(/\r?\n/)) {
    const linha = bruta.trim() // trim também remove o BOM do começo do arquivo
    if (!linha) continue // linha em branco

    const campos = camposCsv(linha)
    if (campos.length < 5) {
      ignoradas++
      continue
    }

    const dataCompra = dataBRParaIso(campos[0]!)
    // Colapsa espaços repetidos do extrato (ex.: "AMAZON BR     SAO PAULO  BRA").
    const lancamento = campos[1]!.trim().replace(/\s+/g, ' ')
    const tipo = campos[3]!.trim()
    const valorCentavos = parseValorBR(campos[4]!)

    // Cabeçalho ou linha inválida.
    if (dataCompra === null || !lancamento || valorCentavos === null) {
      if (campos[0]!.trim().toLowerCase() !== 'data') ignoradas++
      continue
    }

    // Pagamento da fatura anterior: não é lançamento desta fatura.
    if (valorCentavos < 0 && /pagamento de fatura/i.test(lancamento)) {
      ignoradas++
      continue
    }

    const m = tipo.match(RE_PARCELA)
    const parcelaAtual = m ? Number(m[1]) : 1
    const parcelaTotal = m ? Number(m[2]) : 1

    linhas.push({
      // O título é imutável e é o vínculo de deduplicação. Como a parcela não vem
      // no texto do Inter, acrescentamos o sufixo para distinguir 2/10 de 3/10
      // (mesmo nome, valor e data) em meses diferentes.
      tituloOriginal: m ? `${lancamento} - Parcela ${parcelaAtual}/${parcelaTotal}` : lancamento,
      tituloBase: lancamento,
      dataCompra,
      valorCentavos,
      parcelaAtual,
      parcelaTotal,
    })
  }

  return { linhas, ignoradas }
}
