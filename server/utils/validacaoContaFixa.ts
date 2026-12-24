// Validação dos dados de uma conta fixa. Função pura (sem h3), testável;
// a rota traduz o erro em `createError(400)`. Molde de `validacaoCompra.ts`.

export interface DadosContaFixa {
  descricao: string
  valorPadraoCentavos: number
  diaVencimento: number
  categoriaId: number | null
}

export type ResultadoValidacaoContaFixa =
  | { valido: true, dados: DadosContaFixa }
  | { valido: false, erro: string }

export function validarDadosContaFixa(corpo: unknown): ResultadoValidacaoContaFixa {
  if (typeof corpo !== 'object' || corpo === null) {
    return { valido: false, erro: 'Corpo inválido' }
  }
  const c = corpo as Record<string, unknown>

  const descricao = typeof c.descricao === 'string' ? c.descricao.trim() : ''
  if (!descricao) return { valido: false, erro: 'Descrição é obrigatória' }

  if (
    typeof c.valorPadraoCentavos !== 'number'
    || !Number.isInteger(c.valorPadraoCentavos)
    || c.valorPadraoCentavos <= 0
  ) {
    return { valido: false, erro: 'Valor deve ser um inteiro em centavos > 0' }
  }

  if (
    typeof c.diaVencimento !== 'number'
    || !Number.isInteger(c.diaVencimento)
    || c.diaVencimento < 1
    || c.diaVencimento > 31
  ) {
    return { valido: false, erro: 'Dia de vencimento deve ser de 1 a 31' }
  }

  let categoriaId: number | null = null
  if (c.categoriaId !== undefined && c.categoriaId !== null) {
    if (typeof c.categoriaId !== 'number' || !Number.isInteger(c.categoriaId) || c.categoriaId <= 0) {
      return { valido: false, erro: 'Categoria inválida' }
    }
    categoriaId = c.categoriaId
  }

  return {
    valido: true,
    dados: { descricao, valorPadraoCentavos: c.valorPadraoCentavos, diaVencimento: c.diaVencimento, categoriaId },
  }
}
