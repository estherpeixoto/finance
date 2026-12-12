// Validação dos dados de um cartão. Função pura (sem h3), para ser testável;
// a rota traduz o erro em `createError(400)`.

export interface DadosCartao {
  nome: string
  cor: string
  limiteCentavos: number
  diaFechamento: number
  diaVencimento: number
}

export type ResultadoValidacao =
  | { valido: true, dados: DadosCartao }
  | { valido: false, erro: string }

function ehInteiro(v: unknown): v is number {
  return typeof v === 'number' && Number.isInteger(v)
}

function diaValido(v: unknown): v is number {
  return ehInteiro(v) && v >= 1 && v <= 31
}

export function validarDadosCartao(corpo: unknown): ResultadoValidacao {
  if (typeof corpo !== 'object' || corpo === null) {
    return { valido: false, erro: 'Corpo inválido' }
  }
  const c = corpo as Record<string, unknown>

  const nome = typeof c.nome === 'string' ? c.nome.trim() : ''
  if (!nome) return { valido: false, erro: 'Nome é obrigatório' }

  if (typeof c.cor !== 'string' || !/^#[0-9a-fA-F]{6}$/.test(c.cor)) {
    return { valido: false, erro: 'Cor deve ser um hex #RRGGBB' }
  }

  if (!ehInteiro(c.limiteCentavos) || c.limiteCentavos < 0) {
    return { valido: false, erro: 'Limite deve ser um inteiro em centavos ≥ 0' }
  }

  if (!diaValido(c.diaFechamento)) {
    return { valido: false, erro: 'Dia de fechamento deve ser inteiro de 1 a 31' }
  }

  if (!diaValido(c.diaVencimento)) {
    return { valido: false, erro: 'Dia de vencimento deve ser inteiro de 1 a 31' }
  }

  return {
    valido: true,
    dados: {
      nome,
      cor: c.cor,
      limiteCentavos: c.limiteCentavos,
      diaFechamento: c.diaFechamento,
      diaVencimento: c.diaVencimento,
    },
  }
}
