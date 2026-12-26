import { describe, expect, it } from 'vitest'
import { eq } from 'drizzle-orm'
import { compra as compraTable } from '../server/db/schema'
import { arquivarCompra } from '../server/utils/compra'
import { criarDivisao, divisoesDaParcela } from '../server/utils/divisao'
import { lancamentosDaFatura, obterFaturaDoVencimento, totalFatura } from '../server/utils/fatura'
import { parseInter } from '../server/utils/importadores/inter'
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

  it('reimportar preserva as divisões de uma parcela', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Nubank', diaFechamento: 3, diaVencimento: 14 })
    importar(db, cartao.id)

    const fatura = obterFaturaDoVencimento(db, cartao.id, '2027-01-14')
    const economart = lancamentosDaFatura(db, fatura.id).find(l => l.descricao === 'Economart')!
    criarDivisao(db, economart.parcelaId, { nome: 'Amiga', valorCentavos: 10000 })

    // Reimportar o mesmo extrato não recria a parcela, então a divisão permanece.
    const segunda = importar(db, cartao.id)
    expect(segunda.importados).toBe(0)

    const divisoes = divisoesDaParcela(db, economart.parcelaId)
    expect(divisoes).toHaveLength(1)
    expect(divisoes[0]!.pessoa).toBe('Amiga')
    expect(divisoes[0]!.valorCentavos).toBe(10000)

    // E o lançamento continua mostrando o a receber.
    const economartDepois = lancamentosDaFatura(db, fatura.id).find(l => l.descricao === 'Economart')!
    expect(economartDepois.aReceberCentavos).toBe(10000)
  })

  it('Inter: parcelas seguintes da mesma compra não colidem na dedup', () => {
    // No Inter a parcela vem em coluna à parte e a data é sempre a da compra
    // original. Sem o sufixo de parcela no título, 2/10 e 3/10 (mesmo nome, valor
    // e data) teriam a mesma chave e a segunda sumiria como "duplicada".
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Inter', diaFechamento: 3, diaVencimento: 14 })
    const CABECALHO = '"Data","Lançamento","Categoria","Tipo","Valor"'
    const linha = (p: number) =>
      `"11/11/2026","AMAZON BR              SAO PAULO     BRA","VESTUARIO","Parcela ${p}/10","R$ 191,19"`

    const janeiro = parseInter(`${CABECALHO}\n${linha(2)}`).linhas
    const fevereiro = parseInter(`${CABECALHO}\n${linha(3)}`).linhas

    const r1 = importarLancamentos(db, { cartaoId: cartao.id, vencimento: '2027-01-14', origem: 'inter', linhas: janeiro })
    const r2 = importarLancamentos(db, { cartaoId: cartao.id, vencimento: '2027-02-14', origem: 'inter', linhas: fevereiro })

    expect(r1).toEqual({ importados: 1, duplicados: 0 })
    expect(r2).toEqual({ importados: 1, duplicados: 0 }) // não foi tratada como duplicada
    expect(db.select().from(compraTable).all()).toHaveLength(2)
  })

  it('reimportar não ressuscita um lançamento arquivado', () => {
    const db = criarDbDeTeste()
    const cartao = inserirCartao(db, { nome: 'Nubank', diaFechamento: 3, diaVencimento: 14 })
    importar(db, cartao.id)

    const fatura = obterFaturaDoVencimento(db, cartao.id, '2027-01-14')
    const alvo = db
      .select()
      .from(compraTable)
      .where(eq(compraTable.tituloOriginal, 'Loja do Elton - Parcela 5/5'))
      .get()!
    arquivarCompra(db, alvo.id, true)

    const totalComArquivado = totalFatura(db, fatura.id)
    expect(totalComArquivado).toBe(29353 + 6457) // 80000 do arquivado fora do total

    // A chave de deduplicação permanece, então reimportar pula a linha arquivada.
    const segunda = importar(db, cartao.id)
    expect(segunda).toEqual({ importados: 0, duplicados: 3 })

    const depois = db.select().from(compraTable).where(eq(compraTable.id, alvo.id)).get()!
    expect(depois.arquivadaEm).not.toBeNull() // continua arquivado
    expect(totalFatura(db, fatura.id)).toBe(totalComArquivado) // segue fora do total
    expect(lancamentosDaFatura(db, fatura.id)).toHaveLength(2) // só os ativos
  })
})
