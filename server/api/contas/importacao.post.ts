import { inArray } from 'drizzle-orm'
import { useDb } from '../../db'
import { contaFixa } from '../../db/schema'
import { importarContasFixas, parseContasCsv } from '../../utils/importarContasFixas'

// Importa contas fixas de um CSV `descricao;valor;data_vencimento`. Vínculo por descrição.
// Sem `confirmar`: só devolve a prévia (quais são novas / já vinculadas), sem gravar.
// Com `confirmar: true`: grava (find-or-create por descrição) e devolve o resumo.
export default defineEventHandler(async (event) => {
  const corpo = await readBody(event) as Record<string, unknown> | null
  const conteudo = typeof corpo?.conteudo === 'string' ? corpo.conteudo : ''
  if (!conteudo.trim()) {
    throw createError({ statusCode: 400, statusMessage: 'Arquivo vazio' })
  }

  let linhas
  try {
    linhas = parseContasCsv(conteudo)
  }
  catch (e) {
    const msg = e instanceof Error ? e.message : 'Não foi possível ler o arquivo'
    throw createError({ statusCode: 400, statusMessage: msg })
  }
  if (!linhas.length) {
    throw createError({ statusCode: 400, statusMessage: 'Nenhuma conta reconhecida no arquivo' })
  }

  const db = useDb()

  // Classifica cada linha como nova ou já vinculada (para a prévia e o resumo).
  const descricoes = linhas.map(l => l.descricao)
  const existentes = new Set(
    db.select({ descricao: contaFixa.descricao })
      .from(contaFixa)
      .where(inArray(contaFixa.descricao, descricoes))
      .all()
      .map(r => r.descricao),
  )
  const previa = linhas.map(l => ({ ...l, nova: !existentes.has(l.descricao) }))
  const novas = previa.filter(l => l.nova).length
  const atualizadas = previa.length - novas

  if (corpo?.confirmar !== true) {
    return { preview: true, linhas: previa, novas, atualizadas, total: linhas.length }
  }

  const resultado = importarContasFixas(db, linhas)
  return { preview: false, ...resultado }
})
