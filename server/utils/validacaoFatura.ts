// Validação das datas de uma fatura (edição). Função pura, testável;
// a rota traduz o erro em `createError(400)`.

export interface DatasFatura {
  dataFechamento: string
  dataVencimento: string
}

export type ResultadoValidacaoFatura =
  | { valido: true, dados: DatasFatura }
  | { valido: false, erro: string }

function dataValida(v: unknown): v is string {
  return typeof v === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(v)
}

export function validarDatasFatura(corpo: unknown): ResultadoValidacaoFatura {
  if (typeof corpo !== 'object' || corpo === null) {
    return { valido: false, erro: 'Corpo inválido' }
  }
  const c = corpo as Record<string, unknown>

  if (!dataValida(c.dataFechamento)) {
    return { valido: false, erro: 'Data de fechamento deve ser YYYY-MM-DD' }
  }
  if (!dataValida(c.dataVencimento)) {
    return { valido: false, erro: 'Data de vencimento deve ser YYYY-MM-DD' }
  }
  // Comparação lexicográfica de YYYY-MM-DD = cronológica.
  if (c.dataVencimento < c.dataFechamento) {
    return { valido: false, erro: 'O vencimento não pode ser anterior ao fechamento' }
  }

  return {
    valido: true,
    dados: { dataFechamento: c.dataFechamento, dataVencimento: c.dataVencimento },
  }
}
