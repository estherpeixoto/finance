import { useDb } from '../../db'
import { contasDoMes, totaisDoMes } from '../../utils/contaFixa'
import { hojeEmSaoPaulo } from '../../utils/datas'

// Contas (ocorrências) de um mês `YYYY-MM` (padrão: mês de hoje em SP).
// Gera as ocorrências do mês se ainda não existirem (lazy, idempotente).
export default defineEventHandler((event) => {
  const q = getQuery(event)
  const hoje = hojeEmSaoPaulo()
  const mes = typeof q.mes === 'string' && /^\d{4}-\d{2}$/.test(q.mes) ? q.mes : hoje.slice(0, 7)

  const db = useDb()
  const contas = contasDoMes(db, mes, hoje)
  return { mes, contas, ...totaisDoMes(contas) }
})
