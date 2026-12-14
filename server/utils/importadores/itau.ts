// Parser da planilha (.xlsx) de "Demonstrativo de Lançamentos" do Itaú.
//
// O Itaú disponibiliza um xlsx (um zip com XMLs). Em vez de uma lib pesada de
// planilha, descompactamos com `fflate` e lemos os dois XMLs que importam:
// `xl/sharedStrings.xml` (textos) e `xl/worksheets/sheet1.xml` (células).
//
// Layout observado:
// - Uma tabela com cabeçalho `Data | Lançamento | Parcelamento | Valor | ...`.
// - Cada transação: col B = data (serial do Excel), C = descrição, D = "Parcela X
//   de Y" (ou vazio), E = valor (número; negativo = pagamento/estorno).
// - O vencimento da fatura vem numa célula própria sob o rótulo "Vencimento".
//
// A conversão de valor usa matemática inteira (centavos), sem float.
import { strFromU8, unzipSync } from 'fflate'
import type { LinhaImportada, ResultadoParse } from './tipos'

// --- utilidades de XML (parsing mínimo, suficiente para estes arquivos) ---

/** Decodifica entidades XML comuns (&amp; &lt; &gt; &quot; &apos; e numéricas). */
function decodeEntidades(texto: string): string {
  return texto.replace(/&(#x?[0-9a-fA-F]+|amp|lt|gt|quot|apos);/g, (_, e: string) => {
    switch (e) {
      case 'amp': return '&'
      case 'lt': return '<'
      case 'gt': return '>'
      case 'quot': return '"'
      case 'apos': return '\''
      default:
        return e[1] === 'x' || e[1] === 'X'
          ? String.fromCodePoint(Number.parseInt(e.slice(2), 16))
          : String.fromCodePoint(Number.parseInt(e.slice(1), 10))
    }
  })
}

/** Lê a tabela de strings compartilhadas: cada <si> vira uma string (concatena os <t>). */
function lerSharedStrings(xml: string): string[] {
  const out: string[] = []
  for (const m of xml.matchAll(/<si>([\s\S]*?)<\/si>/g)) {
    const bloco = m[1]!
    let texto = ''
    for (const t of bloco.matchAll(/<t[^>]*>([\s\S]*?)<\/t>/g)) texto += t[1]!
    out.push(decodeEntidades(texto))
  }
  return out
}

/** "B18" → { col: 'B', row: 18 }. */
function refCelula(ref: string): { col: string, row: number } {
  const m = ref.match(/^([A-Z]+)(\d+)$/)!
  return { col: m[1]!, row: Number(m[2]) }
}

export interface CelulaItau {
  valor: string // texto cru do <v> (índice se for string compartilhada)
  ehString: boolean // t="s"
}
export type LinhaPlanilha = Record<string, CelulaItau> // col → célula

/** Lê as linhas da planilha como mapas coluna→célula, na ordem do arquivo. */
function lerLinhas(sheetXml: string): { row: number, celulas: LinhaPlanilha }[] {
  const linhas: { row: number, celulas: LinhaPlanilha }[] = []
  for (const rm of sheetXml.matchAll(/<row[^>]*\br="(\d+)"[^>]*>([\s\S]*?)<\/row>/g)) {
    const row = Number(rm[1])
    const celulas: LinhaPlanilha = {}
    for (const cm of rm[2]!.matchAll(/<c\b([^>]*)>([\s\S]*?)<\/c>/g)) {
      const attrs = cm[1]!
      const ref = attrs.match(/\br="([A-Z]+\d+)"/)
      if (!ref) continue
      const { col } = refCelula(ref[1]!)
      const ehString = /\bt="s"/.test(attrs)
      const vm = cm[2]!.match(/<v>([\s\S]*?)<\/v>/)
      celulas[col] = { valor: vm ? vm[1]! : '', ehString }
    }
    linhas.push({ row, celulas })
  }
  return linhas
}

/** Texto de uma célula (resolve string compartilhada); '' quando vazia/ausente. */
function textoCelula(cel: CelulaItau | undefined, shared: string[]): string {
  if (!cel) return ''
  if (cel.ehString) return shared[Number(cel.valor)] ?? ''
  return cel.valor
}

// --- conversões de domínio ---

/** "463.15" → 46315; "-494.36" → -49436. Inteiro no caminho comum, sem float. */
export function parseValorDecimal(texto: string): number | null {
  const limpo = texto.trim()
  if (!limpo) return null
  const m = limpo.match(/^(-?)(\d+)(?:\.(\d{1,2}))?$/)
  if (m) {
    const inteiro = Number(m[2])
    const frac = Number(((m[3] ?? '') + '00').slice(0, 2))
    const centavos = inteiro * 100 + frac
    return m[1] === '-' ? -centavos : centavos
  }
  // Fallback para representações com mais casas (float cru do Excel).
  const n = Number(limpo)
  if (!Number.isFinite(n)) return null
  return Math.round(n * 100)
}

/** Serial de data do Excel (base 1899-12-30) → "YYYY-MM-DD" (UTC, sem hora). */
export function serialParaData(serial: number): string | null {
  if (!Number.isFinite(serial) || serial <= 0) return null
  const ms = Date.UTC(1899, 11, 30) + Math.round(serial) * 86400000
  return new Date(ms).toISOString().slice(0, 10)
}

const RE_PARCELA = /Parcela\s+(\d+)\s+de\s+(\d+)/i

/**
 * Parser puro da planilha a partir dos dois XMLs. Separado de `parseItau` para
 * ser testável sem descompactar. Uma linha é uma transação quando tem data
 * (serial em B), descrição (texto em C) e valor numérico em E.
 */
export function parsePlanilhaItau(sharedXml: string, sheetXml: string): ResultadoParse {
  const shared = lerSharedStrings(sharedXml)
  const linhasPlan = lerLinhas(sheetXml)

  const linhas: LinhaImportada[] = []
  let ignoradas = 0
  let vencimentoDetectado: string | null = null

  // Vencimento: célula numérica logo abaixo do rótulo "Vencimento".
  const rotulo = linhasPlan.find(l =>
    Object.values(l.celulas).some(c => textoCelula(c, shared).trim() === 'Vencimento'),
  )
  if (rotulo) {
    const colVenc = Object.keys(rotulo.celulas).find(col =>
      textoCelula(rotulo.celulas[col], shared).trim() === 'Vencimento',
    )!
    for (const l of linhasPlan) {
      if (l.row <= rotulo.row) continue
      const cel = l.celulas[colVenc]
      if (cel && !cel.ehString && cel.valor) {
        vencimentoDetectado = serialParaData(Number(cel.valor))
        break
      }
    }
  }

  for (const { celulas } of linhasPlan) {
    const celData = celulas.B
    const celValor = celulas.E
    const descricao = textoCelula(celulas.C, shared).trim()

    // Transação: B numérico (data), C texto não-vazio, E numérico (valor).
    const ehData = celData && !celData.ehString && celData.valor !== ''
    const ehValor = celValor && !celValor.ehString && celValor.valor !== ''
    if (!ehData || !ehValor || !descricao) continue

    const dataCompra = serialParaData(Number(celData.valor))
    const valorCentavos = parseValorDecimal(celValor.valor)
    if (dataCompra === null || valorCentavos === null) {
      ignoradas++
      continue
    }

    const parcelamento = textoCelula(celulas.D, shared)
    const mp = parcelamento.match(RE_PARCELA)

    linhas.push({
      tituloOriginal: descricao, // imutável = o vínculo de deduplicação
      tituloBase: descricao, // no Itaú a parcela vem em coluna à parte
      dataCompra,
      valorCentavos,
      parcelaAtual: mp ? Number(mp[1]) : 1,
      parcelaTotal: mp ? Number(mp[2]) : 1,
    })
  }

  return { linhas, ignoradas, vencimentoDetectado }
}

/** Lê a planilha a partir dos bytes do xlsx (um zip). */
export function lerPlanilhaItau(bytes: Uint8Array): ResultadoParse {
  let arquivos: Record<string, Uint8Array>
  try {
    arquivos = unzipSync(bytes)
  }
  catch {
    throw new Error('Arquivo xlsx inválido')
  }
  const shared = arquivos['xl/sharedStrings.xml']
  const sheet = arquivos['xl/worksheets/sheet1.xml']
  if (!sheet) throw new Error('Planilha do Itaú não reconhecida')
  return parsePlanilhaItau(shared ? strFromU8(shared) : '', strFromU8(sheet))
}

/** Entrada do registro: recebe o conteúdo do arquivo em base64. */
export function parseItau(conteudoBase64: string): ResultadoParse {
  const bytes = Uint8Array.from(Buffer.from(conteudoBase64, 'base64'))
  return lerPlanilhaItau(bytes)
}
