// Validação dos dados de uma compra. Função pura (sem h3), testável;
// a rota traduz o erro em `createError(400)`.

export interface DadosCompra {
  descricao: string
  categoriaId: number
  valorTotalCentavos: number
  numParcelas: number
  faturaId: number
  dataCompra: string | null
}

export type ResultadoValidacaoCompra =
  | { valido: true, dados: DadosCompra }
  | { valido: false, erro: string }

function inteiroPositivo(v: unknown): v is number {
  return typeof v === 'number' && Number.isInteger(v) && v > 0
}

export function validarDadosCompra(corpo: unknown): ResultadoValidacaoCompra {
  if (typeof corpo !== 'object' || corpo === null) {
    return { valido: false, erro: 'Corpo inválido' }
  }
  const c = corpo as Record<string, unknown>

  const descricao = typeof c.descricao === 'string' ? c.descricao.trim() : ''
  if (!descricao) return { valido: false, erro: 'Descrição é obrigatória' }

  if (!inteiroPositivo(c.categoriaId)) {
    return { valido: false, erro: 'Categoria é obrigatória' }
  }

  if (!inteiroPositivo(c.valorTotalCentavos)) {
    return { valido: false, erro: 'Valor deve ser um inteiro em centavos > 0' }
  }

  if (
    typeof c.numParcelas !== 'number'
    || !Number.isInteger(c.numParcelas)
    || c.numParcelas < 1
    || c.numParcelas > 24
  ) {
    return { valido: false, erro: 'Número de parcelas deve ser de 1 a 24' }
  }

  if (!inteiroPositivo(c.faturaId)) {
    return { valido: false, erro: 'Fatura é obrigatória' }
  }

  let dataCompra: string | null = null
  if (c.dataCompra !== undefined && c.dataCompra !== null && c.dataCompra !== '') {
    if (typeof c.dataCompra !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(c.dataCompra)) {
      return { valido: false, erro: 'Data da compra deve ser YYYY-MM-DD' }
    }
    dataCompra = c.dataCompra
  }

  return {
    valido: true,
    dados: {
      descricao,
      categoriaId: c.categoriaId,
      valorTotalCentavos: c.valorTotalCentavos,
      numParcelas: c.numParcelas,
      faturaId: c.faturaId,
      dataCompra,
    },
  }
}
