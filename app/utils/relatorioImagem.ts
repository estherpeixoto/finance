// Gera uma imagem PNG do relatório de uma pessoa (o que ela deve) e a compartilha
// pelo Web Share API, ou baixa como fallback. Desenho em Canvas 2D nativo — sem
// dependência nova e sem screenshot do DOM.
//
// Cuidados:
// - Cores em hex fixo (claro): o canvas não resolve `var(--…)` e a imagem não deve
//   depender do modo escuro.
// - Altura calculada antes de desenhar (mudar canvas.height limpa o conteúdo).
// - Só os dados DESTA pessoa entram (nada de outras pessoas, sua parte ou limites):
//   a imagem vai pra terceiros.

export interface LinhaImagem {
  titulo: string
  detalhe?: string
  valor: string
}
export interface SecaoImagem {
  rotulo: string
  linhas: LinhaImagem[]
}
export interface DadosImagemRelatorio {
  titulo: string // ex.: "Acerto de contas"
  pessoa: string
  data: string // ex.: "25/12/2026"
  secoes: SecaoImagem[]
  totalRotulo: string
  totalValor: string
}

const L = 1080 // largura fixa
const PAD = 72
const FAMILIA = 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'

const COR = {
  fundo: '#FFFFFF',
  texto: '#18181B',
  suave: '#71717A',
  acento: '#2563EB',
  divisor: '#E4E4E7',
  cartao: '#FAFAFA',
}

// Alturas do ritmo vertical (px).
const H = {
  topo: 72,
  titulo: 58,
  pessoa: 46,
  data: 40,
  gapCabecalho: 40,
  secaoRotulo: 52,
  linha: 100,
  gapSecao: 24,
  divisor: 56,
  total: 96,
  rodape: 64,
  base: 56,
}

function alturaTotal(dados: DadosImagemRelatorio): number {
  let h = H.topo + H.titulo + H.pessoa + H.data + H.gapCabecalho
  for (const s of dados.secoes) {
    h += H.secaoRotulo + s.linhas.length * H.linha + H.gapSecao
  }
  h += H.divisor + H.total + H.rodape + H.base
  return h
}

/** Trunca `texto` com reticências para caber em `maxLargura` (mede no contexto atual). */
function truncar(ctx: CanvasRenderingContext2D, texto: string, maxLargura: number): string {
  if (ctx.measureText(texto).width <= maxLargura) return texto
  let t = texto
  while (t.length > 1 && ctx.measureText(`${t}…`).width > maxLargura) t = t.slice(0, -1)
  return `${t}…`
}

function desenhar(dados: DadosImagemRelatorio): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = L
  canvas.height = alturaTotal(dados)
  const ctx = canvas.getContext('2d')!

  ctx.fillStyle = COR.fundo
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  ctx.textBaseline = 'alphabetic'

  let y = H.topo

  // Cabeçalho.
  ctx.fillStyle = COR.texto
  ctx.font = `700 42px ${FAMILIA}`
  ctx.fillText(dados.titulo, PAD, y + 42)
  y += H.titulo

  ctx.font = `600 32px ${FAMILIA}`
  ctx.fillText(truncar(ctx, dados.pessoa, L - PAD * 2), PAD, y + 32)
  y += H.pessoa

  ctx.fillStyle = COR.suave
  ctx.font = `400 24px ${FAMILIA}`
  ctx.fillText(dados.data, PAD, y + 24)
  y += H.data + H.gapCabecalho

  // Seções (meses).
  for (const secao of dados.secoes) {
    ctx.fillStyle = COR.suave
    ctx.font = `600 22px ${FAMILIA}`
    ctx.fillText(secao.rotulo.toUpperCase(), PAD, y + 22)
    y += H.secaoRotulo

    for (const linha of secao.linhas) {
      // Cartão de fundo da linha (altura 84 dentro dos 100 do passo).
      ctx.fillStyle = COR.cartao
      arredondado(ctx, PAD, y, L - PAD * 2, H.linha - 16, 16)
      ctx.fill()

      // Valor à direita (reserva espaço antes de truncar o título).
      ctx.fillStyle = COR.texto
      ctx.font = `600 28px ${FAMILIA}`
      const larguraValor = ctx.measureText(linha.valor).width
      ctx.textAlign = 'right'
      ctx.fillText(linha.valor, L - PAD - 24, y + 40)
      ctx.textAlign = 'left'

      const maxTexto = L - PAD * 2 - larguraValor - 24 * 3
      ctx.fillStyle = COR.texto
      ctx.font = `600 28px ${FAMILIA}`
      ctx.fillText(truncar(ctx, linha.titulo, maxTexto), PAD + 24, y + 40)

      if (linha.detalhe) {
        ctx.fillStyle = COR.suave
        ctx.font = `400 22px ${FAMILIA}`
        ctx.fillText(truncar(ctx, linha.detalhe, maxTexto), PAD + 24, y + 70)
      }
      y += H.linha
    }
    y += H.gapSecao
  }

  // Divisor + total.
  ctx.strokeStyle = COR.divisor
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(PAD, y + 12)
  ctx.lineTo(L - PAD, y + 12)
  ctx.stroke()
  y += H.divisor

  ctx.fillStyle = COR.texto
  ctx.font = `600 32px ${FAMILIA}`
  ctx.fillText(dados.totalRotulo, PAD, y + 48)
  ctx.fillStyle = COR.acento
  ctx.font = `700 48px ${FAMILIA}`
  ctx.textAlign = 'right'
  ctx.fillText(dados.totalValor, L - PAD, y + 50)
  ctx.textAlign = 'left'
  y += H.total

  // Rodapé.
  ctx.fillStyle = COR.suave
  ctx.font = `400 22px ${FAMILIA}`
  ctx.fillText('Minhas Finanças', PAD, y + 22)

  return canvas
}

/** Retângulo arredondado no caminho atual (para `fill`). */
function arredondado(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void {
  ctx.beginPath()
  ctx.moveTo(x + r, y)
  ctx.arcTo(x + w, y, x + w, y + h, r)
  ctx.arcTo(x + w, y + h, x, y + h, r)
  ctx.arcTo(x, y + h, x, y, r)
  ctx.arcTo(x, y, x + w, y, r)
  ctx.closePath()
}

/**
 * Gera a imagem e tenta compartilhar (Web Share API com arquivo); se não der,
 * baixa o PNG. `nomeArquivo` sem extensão. Resolve em silêncio se o usuário
 * cancelar o compartilhamento.
 */
export async function compartilharRelatorioImagem(dados: DadosImagemRelatorio, nomeArquivo: string): Promise<void> {
  // Garante as fontes carregadas antes de medir/desenhar (evita layout com fallback).
  try { await document.fonts.ready }
  catch { /* ignora: segue com a fonte disponível */ }

  const canvas = desenhar(dados)
  const blob = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/png'))
  if (!blob) throw new Error('Não foi possível gerar a imagem.')

  const arquivo = new File([blob], `${nomeArquivo}.png`, { type: 'image/png' })

  if (typeof navigator !== 'undefined' && navigator.canShare?.({ files: [arquivo] })) {
    try {
      await navigator.share({ files: [arquivo], title: dados.titulo })
      return
    }
    catch (e) {
      if ((e as Error).name === 'AbortError') return // usuário cancelou
      // Qualquer outra falha do share cai pro download abaixo.
    }
  }

  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = `${nomeArquivo}.png`
  document.body.appendChild(a)
  a.click()
  a.remove()
  URL.revokeObjectURL(url)
}
