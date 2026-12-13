import { describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { compra as compraTable } from '../server/db/schema'
import { lancamentosDaFatura, obterFaturaDoVencimento, totalFatura } from '../server/utils/fatura'
import { parseNubank } from '../server/utils/importadores/nubank'
import { importarLancamentos } from '../server/utils/importacao'
import { criarDbDeTeste, inserirCartao } from './helpers/db'

const CSV = `date,title,amount
2026-12-07,Economart - Parcela 2/2,"293,53"
2026-12-07,Shopee *Shopfavs - Parcela 2/12,"64,57"
2026-12-07,Loja do Elton - Parcela 5/5,"800,00"

1158,10`

function importar(db: ReturnType<typeof criarDbDeTeste>, cartaoId: number) {
  const { linhas } = parseNubank(CSV)
  return importarLancamentos(db, {
    cartaoId,
    vencimento: '2027-01-14',
    origem: 'nubank',
    linhas,
  })
}

describe('importarLancamentos', () => {
  it('cria um lançamento por linha na fatura do vencimento', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Nubank', diaFechamento: 3, diaVencimento: 14 })
    const r = importar(db, cartao.id)

    expect(r).toEqual({ importados: 3, duplicados: 0 })

    const fatura = obterFaturaDoVencimento(db, cartao.id, '2027-01-14')
    expect(fatura.mesReferencia).toBe('2027-01')
    expect(totalFatura(db, fatura.id)).toBe(29353 + 6457 + 80000)

    const lancamentos = lancamentosDaFatura(db, fatura.id)
    expect(lancamentos).toHaveLength(3)
    const shopee = lancamentos.find(l => l.tituloOriginal === 'Shopee *Shopfavs - Parcela 2/12')!
    expect(shopee.descricao).toBe('Shopee *Shopfavs') // nome fantasia inicial = título-base
    expect(shopee.numero).toBe(2)
    expect(shopee.numParcelas).toBe(12)
    expect(shopee.categoria).toBe('Outros')
  })

  it('reimportar o mesmo extrato não duplica', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Nubank', diaFechamento: 3, diaVencimento: 14 })
    importar(db, cartao.id)
    const segunda = importar(db, cartao.id)

    expect(segunda).toEqual({ importados: 0, duplicados: 3 })
    expect(db.select().from(compraTable).all()).toHaveLength(3)
  })

  it('renomear o nome fantasia sobrevive à reimportação (vínculo é o título original)', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Nubank', diaFechamento: 3, diaVencimento: 14 })
    importar(db, cartao.id)

    const alvo = db
      .select()
      .from(compraTable)
      .where(eq(compraTable.tituloOriginal, 'Shopee *Shopfavs - Parcela 2/12'))
      .get()!
    db.update(compraTable).set({ descricao: 'Capinha do celular' }).where(eq(compraTable.id, alvo.id)).run()

    const segunda = importar(db, cartao.id)
    expect(segunda.importados).toBe(0)

    const depois = db.select().from(compraTable).where(eq(compraTable.id, alvo.id)).get()!
    expect(depois.descricao).toBe('Capinha do celular') // nome fantasia preservado
    expect(depois.tituloOriginal).toBe('Shopee *Shopfavs - Parcela 2/12') // vínculo intacto
  })
})
