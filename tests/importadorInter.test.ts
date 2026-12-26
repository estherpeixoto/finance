import { describe, expect, it } from 'vitest'
import { parseInter } from '../server/utils/importadores/inter'

// Trecho fiel ao CSV de exemplo do Banco Inter (fatura com vencimento 01/2027):
// BOM no início, todos os campos entre aspas, data DD/MM/YYYY, valor "R$ x,yy",
// parcela na coluna "Tipo" e uma linha "PAGAMENTO DE FATURA" (valor negativo).
const CSV = `\uFEFF"Data","Lançamento","Categoria","Tipo","Valor"
"22/12/2026","DL*GOOGLE My Fin","ENTRETENIMENTO","Compra à vista","R$ 13,90"
"20/12/2026","DL GOOGLE KLWP L       SAO PAULO     BRA","ENTRETENIMENTO","Compra à vista","R$ 15,00"
"20/12/2026","DL GOOGLE FISHPR       SAO PAULO     BRA","ENTRETENIMENTO","Compra à vista","R$ 16,99"
"19/12/2026","IOF INTERNACIONAL","OUTROS","Compra à vista","R$ 0,70"
"19/12/2026","IFD EVANDRA APARECIDA  MURIAE        BRA","RESTAURANTES","Compra à vista","R$ 63,19"
"19/12/2026","IFD ARMAZEM PET DE MUR MURIAE        BRA","PETSHOP","Compra à vista","R$ 75,48"
"17/12/2026","SONGSTERR COM          MADISON       WI","COMPRAS","Compra à vista","R$ 19,90"
"16/12/2026","DL GOOGLE YouTub       SAO PAULO     BRA","ENTRETENIMENTO","Compra à vista","R$ 26,90"
"15/12/2026","DL GOOGLE YouTub       SAO PAULO     BRA","ENTRETENIMENTO","Compra à vista","R$ 11,99"
"08/12/2026","IOF INTERNACIONAL","OUTROS","Compra à vista","R$ 3,85"
"07/12/2026","PAGAMENTO DE FATURA","OUTROS","Compra à vista","-R$ 894,27"
"07/12/2026","ANTHROPIC  CLAUDE SUB  SAN FRANCISCO CA","COMPRAS","Compra à vista","R$ 110,00"
"11/11/2026","AMAZON BR              SAO PAULO     BRA","VESTUARIO","Parcela 2/10","R$ 191,19"
"01/11/2026","MP  ALIEXPRESS         Osasco        BRA","SERVICOS","Parcela 2/3","R$ 202,30"
"01/11/2026","SHOPEE  NEWPETOficial  Franco Da Roc BRA","VESTUARIO","Parcela 2/4","R$ 76,16"`

describe('parseInter', () => {
  it('lê os 14 lançamentos e ignora cabeçalho e o pagamento da fatura', () => {
    const { linhas, ignoradas } = parseInter(CSV)
    expect(linhas).toHaveLength(14)
    expect(ignoradas).toBe(1) // "PAGAMENTO DE FATURA" (negativo)
  })

  it('não importa a linha "PAGAMENTO DE FATURA"', () => {
    const { linhas } = parseInter(CSV)
    expect(linhas.some(l => /pagamento/i.test(l.tituloBase))).toBe(false)
  })

  it('converte data DD/MM/YYYY, "R$ x,yy" em centavos e colapsa espaços', () => {
    const { linhas } = parseInter(CSV)
    const anthropic = linhas.find(l => l.tituloBase.startsWith('ANTHROPIC'))!
    expect(anthropic.tituloBase).toBe('ANTHROPIC CLAUDE SUB SAN FRANCISCO CA')
    expect(anthropic.valorCentavos).toBe(11000)
    expect(anthropic.dataCompra).toBe('2026-12-07')
    expect(anthropic.parcelaAtual).toBe(1)
    expect(anthropic.parcelaTotal).toBe(1)
  })

  it('lê a parcela k/n da coluna "Tipo" e a inclui no título original', () => {
    const { linhas } = parseInter(CSV)
    const amazon = linhas.find(l => l.tituloBase.startsWith('AMAZON'))!
    expect(amazon.parcelaAtual).toBe(2)
    expect(amazon.parcelaTotal).toBe(10)
    expect(amazon.valorCentavos).toBe(19119)
    expect(amazon.tituloBase).toBe('AMAZON BR SAO PAULO BRA')
    // Parcela no título original = vínculo de dedup que distingue 2/10 de 3/10.
    expect(amazon.tituloOriginal).toBe('AMAZON BR SAO PAULO BRA - Parcela 2/10')
  })

  it('a soma dos lançamentos bate (82755 centavos, sem o pagamento)', () => {
    const { linhas } = parseInter(CSV)
    const soma = linhas.reduce((s, l) => s + l.valorCentavos, 0)
    expect(soma).toBe(82755)
  })
})
