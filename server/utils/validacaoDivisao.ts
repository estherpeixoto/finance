// Validação dos dados de uma divisão. Funções puras (sem h3), testáveis;
// a rota traduz o erro em `createError(400)`.

function inteiroPositivo(v: unknown): v is number {
  return typeof v === 'number' && Number.isInteger(v) && v > 0
}

export interface DadosDivisao {
  pessoaId?: number
  nome?: string
  valorCentavos: number
}

export type ResultadoValidacaoDivisao =
  | { valido: true, dados: DadosDivisao }
  | { valido: false, erro: string }

/** Valida o corpo de criação de uma divisão: (pessoaId ou nome) + valor. */
export function validarDadosDivisao(corpo: unknown): ResultadoValidacaoDivisao {
  if (typeof corpo !== 'object' || corpo === null) {
    return { valido: false, erro: 'Corpo inválido' }
  }
  const c = corpo as Record<string, unknown>

  const temPessoaId = inteiroPositivo(c.pessoaId)
  const nome = typeof c.nome === 'string' ? c.nome.trim() : ''
  if (!temPessoaId && !nome) {
    return { valido: false, erro: 'Informe a pessoa (pessoaId ou nome)' }
  }

  if (!inteiroPositivo(c.valorCentavos)) {
    return { valido: false, erro: 'Valor deve ser um inteiro em centavos > 0' }
  }

  return {
    valido: true,
    dados: {
      pessoaId: temPessoaId ? (c.pessoaId as number) : undefined,
      nome: nome || undefined,
      valorCentavos: c.valorCentavos as number,
    },
  }
}

/**
 * A soma das divisões não pode passar do valor da parcela.
 * `novoTotal` = soma já existente (excluindo a divisão editada) + o novo valor.
 */
export function cabeNaParcela(novoTotal: number, valorParcela: number): boolean {
  return novoTotal <= valorParcela
}
