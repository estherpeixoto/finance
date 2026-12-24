import { useDb } from '../../db'
import { hojeEmSaoPaulo } from '../../utils/datas'
import { totaisPorPessoa } from '../../utils/divisao'
import { totaisPorPessoaContas } from '../../utils/divisaoConta'

// Pessoas com o total que devem (divisões em aberto), maior primeiro.
// Soma o "a receber" das faturas (divisao) e das contas da casa (divisao_conta).
export default defineEventHandler(() => {
  const db = useDb()
  const mesAtual = hojeEmSaoPaulo().slice(0, 7)

  const mapa = new Map<number, { pessoaId: number, pessoa: string, aReceberCentavos: number }>()
  for (const r of totaisPorPessoa(db)) {
    mapa.set(r.pessoaId, { ...r })
  }
  for (const r of totaisPorPessoaContas(db, mesAtual)) {
    const e = mapa.get(r.pessoaId)
    if (e) e.aReceberCentavos += r.aReceberCentavos
    else mapa.set(r.pessoaId, { ...r })
  }

  return [...mapa.values()].sort(
    (a, b) => b.aReceberCentavos - a.aReceberCentavos || a.pessoa.localeCompare(b.pessoa),
  )
})
