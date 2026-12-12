import { describe, expect, it } from 'vitest'
import { validarDatasFatura } from '../server/utils/validacaoFatura'

describe('validarDatasFatura', () => {
  it('aceita datas válidas com vencimento após o fechamento', () => {
    const r = validarDatasFatura({ dataFechamento: '2026-11-15', dataVencimento: '2026-11-25' })
    expect(r.valido).toBe(true)
    if (r.valido) expect(r.dados).toEqual({ dataFechamento: '2026-11-15', dataVencimento: '2026-11-25' })
  })

  it('aceita vencimento igual ao fechamento', () => {
    const r = validarDatasFatura({ dataFechamento: '2026-11-15', dataVencimento: '2026-11-15' })
    expect(r.valido).toBe(true)
  })

  it('rejeita formato inválido', () => {
    expect(validarDatasFatura({ dataFechamento: '15/11/2026', dataVencimento: '2026-11-25' }).valido).toBe(false)
    expect(validarDatasFatura({ dataFechamento: '2026-11-15', dataVencimento: 'amanhã' }).valido).toBe(false)
  })

  it('rejeita vencimento anterior ao fechamento', () => {
    const r = validarDatasFatura({ dataFechamento: '2026-11-25', dataVencimento: '2026-11-15' })
    expect(r.valido).toBe(false)
  })

  it('rejeita corpo não-objeto', () => {
    expect(validarDatasFatura(null).valido).toBe(false)
    expect(validarDatasFatura('x').valido).toBe(false)
  })
})
