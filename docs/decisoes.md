# Decisões

Uma linha por decisão: o quê e por quê.

| data | decisão | por quê |
|---|---|---|
| 2026-11-20 | Nuxt em vez de Next | Preferência da stack; o Nitro resolve a API sem backend separado |
| 2026-11-20 | PWA em vez de app nativo | Uma base para web e mobile, sem loja de apps |
| 2026-11-20 | Lançamento aponta para `fatura_id`, não deriva da data | Ao lançar, a compra cai na fatura aberta; a data da compra não importa para o fluxo |
| 2026-11-20 | Fechamento automático, pagamento manual | Fechamento é previsível pela data; pagamento precisa de confirmação |
| 2026-11-20 | Status da fatura derivado na leitura | Dispensa cron/job; só `paga_em` é gravado |
| 2026-11-20 | Datas copiadas do cartão para cada fatura, editáveis | Bancos movem fechamento/vencimento em feriados |
| 2026-11-20 | Valores em centavos (inteiro) | Evita erro de arredondamento de float |
| 2026-11-20 | Compra + parcelas como registros separados | Facilita editar, excluir e somar por fatura |
| 2026-11-20 | SQLite + Drizzle | App pessoal, um usuário; simples de rodar e fazer backup |
| 2026-11-20 | Sem login no MVP | Uso individual; proteção no nível de acesso/proxy |
