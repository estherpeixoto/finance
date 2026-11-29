# Modelo de dados e regras

Todos os valores em **centavos (inteiro)**. Todas as datas são `YYYY-MM-DD` (sem hora), avaliadas em `America/Sao_Paulo`.

## Tabelas

### `cartao`
| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| nome | text | |
| cor | text | hex, usado na UI |
| limite_centavos | integer | |
| dia_fechamento | integer | 1–31 |
| dia_vencimento | integer | 1–31 |
| criado_em | text | |

### `fatura`
| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| cartao_id | fk → cartao | |
| mes_referencia | text | `YYYY-MM` = mês do **vencimento** |
| data_fechamento | text | copiada do cartão na criação; editável |
| data_vencimento | text | copiada do cartão na criação; editável |
| paga_em | text, null | única coisa marcada manualmente |

Único: `(cartao_id, mes_referencia)`.

### `compra`
Uma compra é o que o usuário digitou. À vista = 1 parcela.

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| cartao_id | fk → cartao | |
| descricao | text | |
| categoria_id | fk → categoria | |
| valor_total_centavos | integer | |
| num_parcelas | integer | 1–24 |
| data_compra | text, null | informativa; autopreenchida com hoje |
| criado_em | text | |

### `parcela`
O que de fato aparece em cada fatura.

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| compra_id | fk → compra | cascade delete |
| fatura_id | fk → fatura | |
| numero | integer | 1..num_parcelas |
| valor_centavos | integer | |

### `categoria`
| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| nome | text, único | seed: Alimentação, Transporte, Casa, Lazer, Saúde, Outros. Único viabiliza seed idempotente |

## Regras

### Status da fatura (derivado)
```
se paga_em != null           → 'paga'
senão se data_fechamento >= hoje → 'aberta'
senão                         → 'fechada'
```

### `faturaAberta(cartaoId, hoje)`
1. Busca a fatura do cartão com a menor `data_fechamento >= hoje`.
2. Se não existir, cria:
   - `data_fechamento` = próxima ocorrência de `dia_fechamento` em ou após `hoje`
   - `data_vencimento` = próxima ocorrência de `dia_vencimento` **depois** de `data_fechamento`
   - `mes_referencia` = mês de `data_vencimento`
3. Dia inexistente no mês (ex.: 31 em fevereiro) → usar o último dia do mês.

Exemplo (fecha dia 15, vence dia 25), hoje = 20/11:
- fatura aberta: fecha 15/12, vence 25/12 → "Dezembro"
- fatura de Novembro (fechou 15/11, vence 25/11) → "fechada" até ser paga

### `proximaFatura(fatura)`
A fatura do mesmo cartão com o `mes_referencia` seguinte; se não existir, cria com as datas calculadas a partir do cartão.

### Criar compra
1. Recebe `fatura_id` (padrão na UI: a fatura aberta).
2. Divide `valor_total_centavos` em `num_parcelas`: divisão inteira, e **o resto vai na parcela 1**.
3. A parcela 1 vai na fatura escolhida, a parcela N vai em `proximaFatura` aplicada N−1 vezes.
4. Tudo numa transação.

### Total da fatura
Soma de `parcela.valor_centavos` da fatura.

### Limite disponível
`limite_centavos − soma das parcelas em faturas do cartão com paga_em = null`
(inclui fechadas não pagas, a aberta e as futuras).

### Excluir compra
Remove a compra e todas as parcelas. Faturas vazias permanecem (inofensivo).
