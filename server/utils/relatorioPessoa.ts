// Relatório do que uma pessoa deve (divisões em aberto), para a tela de detalhe e
// para a imagem compartilhável. Junta as duas fontes de "a receber" — faturas de
// cartão (`divisao`) e contas da casa (`divisao_conta`) — e agrupa por mês.
//
// Regra importante: os filtros de cada fonte são os mesmos das funções de total
// (`lancamentosDaPessoa` ↔ `totaisPorPessoa`, `lancamentosContaDaPessoa` ↔
// `totaisPorPessoaContas`), então `totalCentavos` aqui bate com o número mostrado
// na lista de pessoas. Só itens EM ABERTO entram (o pedido é "o que ela me deve").
import { eq } from 'drizzle-orm'
import type { BetterSQLite3Database } from 'drizzle-orm/better-sqlite3'
import * as schema from '../db/schema'
import { lancamentosDaPessoa } from './divisao'
import { lancamentosContaDaPessoa } from './divisaoConta'

type Db = BetterSQLite3Database<typeof schema>

export interface ItemRelatorioPessoa {
  origem: 'cartao' | 'conta'
  descricao: string
  cartao: string | null // nome do cartão (origem 'cartao'); null em contas da casa
  mesReferencia: string // YYYY-MM
  numero: number | null // parcela k (origem 'cartao'); null em contas
  numParcelas: number | null // n parcelas (origem 'cartao'); null em contas
  valorCentavos: number
}

export interface GrupoRelatorioPessoa {
  mesReferencia: string // YYYY-MM
  itens: ItemRelatorioPessoa[]
  subtotalCentavos: number
}

export interface RelatorioPessoa {
  pessoaId: number
  pessoa: string
  totalCentavos: number
  grupos: GrupoRelatorioPessoa[] // por mês, do mais antigo para o mais recente
}

/** Monta o relatório de uma pessoa. Lança se a pessoa não existe (→ 404 na API). */
export function relatorioDaPessoa(db: Db, pessoaId: number, mesAtual: string): RelatorioPessoa {
  const pessoa = db.select().from(schema.pessoa).where(eq(schema.pessoa.id, pessoaId)).get()
  if (!pessoa) throw new Error('Pessoa não encontrada')

  const itens: ItemRelatorioPessoa[] = [
    ...lancamentosDaPessoa(db, pessoaId),
    ...lancamentosContaDaPessoa(db, pessoaId, mesAtual).map(l => ({
      ...l,
      cartao: null,
      numero: null,
      numParcelas: null,
    })),
  ]

  const porMes = new Map<string, ItemRelatorioPessoa[]>()
  for (const it of itens) {
    const lista = porMes.get(it.mesReferencia) ?? []
    lista.push(it)
    porMes.set(it.mesReferencia, lista)
  }

  const grupos = [...porMes.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([mesReferencia, itensMes]) => ({
      mesReferencia,
      itens: itensMes.sort((a, b) => a.descricao.localeCompare(b.descricao, 'pt-BR')),
      subtotalCentavos: itensMes.reduce((s, i) => s + i.valorCentavos, 0),
    }))

  return {
    pessoaId: pessoa.id,
    pessoa: pessoa.nome,
    totalCentavos: itens.reduce((s, i) => s + i.valorCentavos, 0),
    grupos,
  }
}
