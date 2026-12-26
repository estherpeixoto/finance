import { useDb } from '../../db'
import { hojeEmSaoPaulo } from '../../utils/datas'
import { meuResumo } from '../../utils/meuResumo'

// "Quanto eu devo, líquido" — a minha linha na tela de Pessoas.
export default defineEventHandler(() => {
  const db = useDb()
  return meuResumo(db, hojeEmSaoPaulo().slice(0, 7))
})
