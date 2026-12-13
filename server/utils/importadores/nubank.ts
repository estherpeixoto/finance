// Parser do CSV de fatura do Nubank. Puro e testável.
//
// Formato: cabeçalho `date,title,amount`; linhas como
//   2026-12-07,Shopee *Shopfavs - Parcela 2/12,"64,57"
// O título pode trazer o sufixo "- Parcela k/n" (nem toda linha terá).
// Linhas em branco, o cabeçalho e linhas sem as 3 colunas válidas (ex.: a última
// linha, que é um total somado à mão) são ignoradas.

export interface LinhaImportada {
  tituloOriginal: string // texto imutável do extrato (o vínculo de deduplicação)
  tituloBase: string // título sem o sufixo "- Parcela k/n" (nome fantasia inicial)
  dataCompra: string // YYYY-MM-DD
  valorCentavos: number
  parcelaAtual: number
  parcelaTotal: number
}

export interface ResultadoParse {
  linhas: LinhaImportada[]
  ignoradas: number
}

/** "293,53" → 29353; "1.234,56" → 123456. Matemática inteira (sem float). */
export function parseValorBR(texto: string): number | null {
  const limpo = texto.trim().replace(/[^\d.,-]/g, '')
  if (!/^-?\d{1,3}(\.\d{3})*(,\d{1,2})?$|^-?\d+(,\d{1,2})?$/.test(limpo)) return null

  const negativo = limpo.startsWith('-')
  const semSinal = limpo.replace('-', '')
  const [inteiro, frac = ''] = semSinal.replace(/\./g, '').split(',')
  const centavos = Number(inteiro) * 100 + Number((frac + '00').slice(0, 2))
  return negativo ? -centavos : centavos
}

/** Divide uma linha CSV em campos, respeitando aspas duplas. */
function camposCsv(linha: string): string[] {
  const campos: string[] = []
  let atual = ''
  let dentroAspas = false
  for (let i = 0; i < linha.length; i++) {
    const c = linha[i]
    if (c === '"') {
      if (dentroAspas && linha[i + 1] === '"') {
        atual += '"'
        i++
      }
      else {
        dentroAspas = !dentroAspas
      }
    }
    else if (c === ',' && !dentroAspas) {
      campos.push(atual)
      atual = ''
    }
    else {
      atual += c
    }
  }
  campos.push(atual)
  return campos
}

const RE_PARCELA = /^(.*?)\s*-\s*Parcela\s+(\d+)\/(\d+)\s*$/i
const RE_DATA = /^\d{4}-\d{2}-\d{2}$/

export function parseNubank(texto: string): ResultadoParse {
  const linhas: LinhaImportada[] = []
  let ignoradas = 0

  for (const bruta of texto.split(/\r?\n/)) {
    const linha = bruta.trim()
    if (!linha) continue // linha em branco

    const campos = camposCsv(linha)
    if (campos.length < 3) {
      ignoradas++ // ex.: a linha do total somado à mão
      continue
    }

    const data = campos[0]!.trim()
    const titulo = campos[1]!.trim()
    const valorCentavos = parseValorBR(campos[2]!)

    // Cabeçalho ou linha inválida.
    if (!RE_DATA.test(data) || !titulo || valorCentavos === null) {
      if (data.toLowerCase() !== 'date') ignoradas++
      continue
    }

    const m = titulo.match(RE_PARCELA)
    linhas.push({
      tituloOriginal: titulo,
      tituloBase: m ? m[1]!.trim() : titulo,
      dataCompra: data,
      valorCentavos,
      parcelaAtual: m ? Number(m[2]) : 1,
      parcelaTotal: m ? Number(m[3]) : 1,
    })
  }

  return { linhas, ignoradas }
}
