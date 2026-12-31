# Modelo de dados e regras

Todos os valores em **centavos (inteiro)**. Todas as datas são `YYYY-MM-DD` (sem hora), avaliadas em `America/Sao_Paulo`.

## Multiusuário (posse)

O app é **multiusuário com dados separados por usuário**. A posse mora em **3 raízes** —
`cartao`, `pessoa`, `conta_fixa` — que têm `user_id` (fk → `users`). Todo o resto **herda o
dono por FK** e não tem coluna própria: `fatura`/`compra` → `cartao`; `parcela` → `compra`;
`divisao` → `parcela`; `conta_mensal` → `conta_fixa`; `divisao_conta` → `conta_mensal`.
`categoria` e `importadores` são **referência global** (sem dono).

Isolamento por **escopo de query**: listagens e agregados filtram pelo `user_id` logado;
acesso a um id de outro dono (na URL **ou no corpo**) responde **404** (não 403, para não
revelar que o dado existe). `user_id` entra nullable com `CHECK (user_id IS NOT NULL) NOT
VALID`: as linhas antigas (do corte SQLite) ficam órfãs e passam, mas todo INSERT novo sem
dono é barrado. Contas são criadas por comando (`usuario:criar`); os dados órfãos são
adotados por `dados:adotar <email>`.

**Senha provisória (primeiro login).** Em `local`/`testing` o seeder cria um usuário inicial
(e-mail/nome via env `SEED_ADMIN_EMAIL`/`SEED_ADMIN_NOME`, senha `admin`) com a coluna `users.must_change_password = true`. **Em
produção o seeder não cria esse usuário** (o initContainer roda `--seed`; semear senha conhecida lá
abriria a conta p/ quem logasse primeiro) — lá a conta nasce por `usuario:criar`. Enquanto a flag estiver
ligada o usuário **loga normalmente**, mas o domínio inteiro responde **403** (`code: "senha_provisoria"`)
via o middleware `exige_senha_definitiva`; só `/me`, `/senha` e `/logout` ficam liberados. Ele define a
senha própria em `PUT /api/senha` (já autenticado, sem pedir a senha atual — a sessão recém-aberta prova
que a conhece), o que zera a flag, mantém esta sessão e derruba as outras. **O `/senha` só vale enquanto a
senha é provisória**: com a flag já `false` responde **403** (`code: "senha_ja_definida"`), para uma sessão
esquecida não trocar a senha sem a atual — a troca comum é pelo fluxo de e-mail (`esqueci-senha`).
`login`/`me` expõem o estado em `trocarSenha` (camelCase). A flag também é zerada ao redefinir por e-mail
(`redefinir-senha`) e pelo `usuario:senha`. O seeder é idempotente (`first_or_create` pelo e-mail):
reexecutar nunca recria nem redefine a senha. A nova senha **não pode ser igual à provisória**
(`hash::check` → 422), senão o admin/seed ainda a conheceria.

**Admin e cadastro de usuários.** `users.is_admin` marca quem acessa a **rotina restrita** `/api/usuarios`
(listar/criar/editar/ativar), atrás de `exige_admin` (não-admin → **403** `nao_autorizado`) dentro do domínio
(logo, exige senha definitiva). Usuários criados por lá nascem **comuns** (`is_admin = false`) e
**provisórios** (trocam no 1º login); o corpo nunca eleva a admin. Só dois papéis ⇒ booleano, sem tabela de
papéis. A conta inicial vira admin por `usuario:admin <email>` (ou `usuario:criar --admin`); a coluna nasce
`false`, ninguém vira admin sozinho. `login`/`me` expõem `admin` (o front mostra o menu). **Não há cadastro
público**: usuários nascem do seeder (dev), do console ou da rotina de admin.

**Desativação.** `users.disabled_at` (nulo = ativa) desativa sem apagar — as FKs `user_id` não têm cascade,
um delete falharia p/ quem tem dados. Conta desativada: o `login` recusa (422, igual a credencial errada) e o
middleware `bloqueia_desativado` responde **401** em todo o grupo protegido (não basta checar no login: o
cookie "remember" abriria outra sessão). O admin não pode desativar a própria conta. Em JSON: `ativo` (= sem
`disabled_at`).

## Tabelas

### `cartao`
| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| user_id | fk → users, null | dono (ver "Multiusuário") |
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
| descricao | text | nome "fantasia" editável (no import, começa como o título-base do CSV) |
| categoria_id | fk → categoria | |
| valor_total_centavos | integer | |
| num_parcelas | integer | 1–24 |
| data_compra | text, null | informativa; autopreenchida com hoje |
| origem | text, null | banco da importação (ex.: `nubank`); null = lançada à mão |
| titulo_original | text, null | texto imutável vindo do CSV — o vínculo de deduplicação |
| importacao_chave | text, null | `origem\|titulo_original\|valor\|data`; null = manual. Único **por cartão** |
| arquivada_em | text, null | null = ativa; preenchida (`YYYY-MM-DD`) = arquivada (soft delete) |
| criado_em | text | |

Deduplicação da importação: o par `(cartao_id, importacao_chave)` é UNIQUE e o insert usa
`ON CONFLICT DO NOTHING`, então reimportar o mesmo extrato **no mesmo cartão** não duplica.
Como a chave é por cartão (não global), o mesmo arquivo importado em **dois cartões** cria os
dois conjuntos — cada cartão tem o seu dono. NULLs são distintos no Postgres, logo compras
manuais (chave null) nunca colidem. Renomear `descricao` não afeta a chave (keyed no
`titulo_original`), então o nome "fantasia" sobrevive a reimportações.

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

### `pessoa`
Cadastro reutilizável de quem se divide uma despesa (não só família).

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| user_id | fk → users, null | dono (ver "Multiusuário") |
| nome | text | find-or-create idempotente pelo nome. Único **por dono**: `(user_id, nome)` |
| criado_em | text | |

### `divisao`
O que uma pessoa deve numa **linha da fatura (parcela)**. É um "a receber".

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| parcela_id | fk → parcela | cascade delete (segue a parcela) |
| pessoa_id | fk → pessoa | |
| valor_centavos | integer | > 0; o que a pessoa deve |
| recebido_em | text, null | null = em aberto; preenchido = quitado (única ação manual) |
| criado_em | text | |

Único: `(parcela_id, pessoa_id)` — cada pessoa aparece uma vez por linha (edita o valor).

### `conta_fixa`
Template recorrente de uma conta da casa (aluguel, luz, internet…). Gera uma ocorrência por mês.

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| user_id | fk → users, null | dono (ver "Multiusuário") |
| descricao | text | nome e vínculo; find-or-create e dedup da importação. Único **por dono**: `(user_id, descricao)` |
| valor_padrao_centavos | integer | palpite inicial de cada mês (o valor pode variar) |
| dia_vencimento | integer | 1–31 (validado) |
| categoria_id | fk → categoria, null | opcional |
| arquivada_em | text, null | null = ativa; preenchida = arquivada/pausada (soft delete). Não gera mais ocorrências |
| criado_em | text | |

### `conta_mensal`
Ocorrência de uma conta fixa num mês. Faz o papel da `parcela` na fatura.

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| conta_fixa_id | fk → conta_fixa | cascade delete |
| mes_referencia | text | `YYYY-MM` |
| valor_centavos | integer | começa = `valor_padrao`; editável no mês (conta que variou) |
| data_vencimento | text | `YYYY-MM-DD` (dia do template dentro do mês, com clamp ao último dia) |
| paga_em | text, null | null = única ação manual |

Único: `(conta_fixa_id, mes_referencia)`.

### `divisao_conta`
A divisão de uma conta do mês entre pessoas — o "a receber" da conta, igual ao da fatura
(`divisao`), mas ligado à `conta_mensal`. Reusa a tabela `pessoa`.

| campo | tipo | nota |
|---|---|---|
| id | integer pk | |
| conta_mensal_id | fk → conta_mensal | cascade delete |
| pessoa_id | fk → pessoa | |
| valor_centavos | integer | > 0 (validado na API) |
| recebido_em | text, null | null = em aberto; preenchido = quitado. Status derivado, ação manual |
| criado_em | text | |

Único: `(conta_mensal_id, pessoa_id)`.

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
Soma de `parcela.valor_centavos` da fatura, **só de compras ativas** (`arquivada_em is null`).

### Limite disponível
`limite_centavos − soma das parcelas em faturas do cartão com paga_em = null`
(inclui fechadas não pagas, a aberta e as futuras), **ignorando compras arquivadas**.

### Excluir compra
Remove a compra e todas as parcelas. Faturas vazias permanecem (inofensivo).

### Arquivar compra (soft delete) (v2)
"Excluir uma dívida" sem perder a linha: grava `compra.arquivada_em = hoje` (SP); desarquivar
grava `null`. Status derivado, ação manual única — como `paga_em` / `recebido_em`.
- **Arquiva-se a compra inteira** (não a parcela): some do total da fatura, do limite, dos
  lançamentos ativos e do "a receber" por pessoa. A seção "Arquivados" da fatura a mostra à parte.
- A linha e a `importacao_chave` permanecem → **reimportar o CSV não ressuscita** a compra
  (o `onConflictDoNothing` pula; conta como duplicado).
- Caso motivador: o Nubank lança "pagamento recebido" como estorno **negativo** que entra na
  fatura e negativa o total; arquivar essa linha restaura o total correto.

### Divisão de despesas (v2)
Dividir uma **linha da fatura (parcela)** com pessoas, para controlar quem deve e quem pagou.
- **É um "a receber": não altera o total da fatura nem o limite do cartão.** Ela continua
  devendo o valor cheio ao cartão; a divisão só rastreia o reembolso.
- `sua parte = valor da parcela − soma das divisões`. Registra-se só o que os outros devem.
- `a receber da linha = soma das divisões com recebido_em = null`. Status é derivado
  (`recebido_em` é a única coisa marcada à mão), como no pagamento da fatura.
- **Invariante:** a soma das divisões de uma parcela não passa do valor da parcela (validado).
- **Dividir igualmente:** `ratear(valor, n)` (resto na 1ª parte, como as parcelas). Incluindo
  a minha parte, rateia por `pessoas + 1` e o resto fica comigo. Substitui as divisões da linha.
- **Sobrevive à reimportação do CSV:** a divisão anexa à `parcela`, que o dedup
  (`onConflictDoNothing` na compra) não recria. `editarCompra` (edição manual) recria as
  parcelas e, por cascade, limpa as divisões daquela compra — itens importados usam o
  endpoint de renomear (não recriam parcela) e não são afetados.

### Relatório por pessoa (Fase 17)
O que uma pessoa deve, detalhado por lançamento, para a tela de detalhe e para a imagem
compartilhável (`relatorioPessoa.ts` → `relatorioDaPessoa`).
- **Mesma regra de inclusão das funções de total**, para o total do relatório bater com o
  número da lista de pessoas: cartão (`lancamentosDaPessoa`) = divisões em aberto de compras
  não arquivadas, **todos os meses**; contas da casa (`lancamentosContaDaPessoa`) = divisões em
  aberto de ocorrências **até o mês seguinte ao atual** (a conta do próximo mês já é cobrança
  planejada; +2 em diante não conta; não filtra `conta_fixa`
  arquivada, igual ao total). **Só itens em aberto** entram.
- Agrupado por `mes_referencia` (mais antigo → mais recente), com subtotal por mês. Nunca por
  `data_compra` (opcional e só informativa).
- **Minha linha "Você"** (`meuResumo.ts`, `GET /api/pessoas/eu`): o quanto EU devo, líquido.
  `líquido = devo − a receber`, onde `devo` = parcelas de compras não arquivadas em faturas
  **não pagas** (todos os meses; inclui compras não divididas) + ocorrências de conta **não
  pagas** até o mês seguinte; e `a receber` = divisões em aberto (o mesmo total do topo da
  tela, então bate). Negativo = tenho mais a receber do que a pagar. Não é uma `pessoa` no
  banco (é o dono implícito): some só na tela, não recebe divisões.
- **Imagem** (`app/utils/relatorioImagem.ts`): render em Canvas 2D nativo (sem dependência),
  exportado em PNG pelo Web Share API (fallback: download). Contém só os dados daquela pessoa
  — nunca outras pessoas, a sua parte ou limites do cartão.

### Importação de fatura (v2)
Um parser por banco em `server/utils/importadores/` (Nubank CSV, Inter CSV, Itaú xlsx). Cada linha do
extrato = **um lançamento** (1 `compra` + 1 `parcela`): o banco já fatiou as parcelas, então
importamos só a parcela que caiu nesta fatura (sem reconstruir a compra inteira).
- A fatura-alvo vem do **vencimento do extrato** (não da data das linhas); find-or-create do
  mês. No Nubank, o vencimento é pré-preenchido pelo nome do arquivo (`..._YYYY-MM-DD.csv`);
  no Itaú, é **detectado na própria planilha** (célula sob "Vencimento").
- `descricao` = título-base; `num_parcelas` = n; `parcela.numero` = k; `categoria_id` = "Outros".
- A linha final de total somada à mão e linhas em branco são ignoradas.

**Nubank (CSV):** `date,title,amount`; parcela no sufixo do título (`- Parcela k/n`); valor
`"293,53"`. O cliente envia o conteúdo como texto.

**Inter (CSV):** `Data,Lançamento,Categoria,Tipo,Valor` (campos entre aspas, BOM no início);
data `DD/MM/YYYY` (sempre a da **compra original**, igual em todas as parcelas); valor
`"R$ 191,19"` / `"-R$ 894,27"`; a parcela vem na coluna **Tipo** (`Parcela k/n` ou `Compra à
vista`), não no título. Como o vínculo de dedup é `origem|titulo_original|valor|data` e a data
se repete entre parcelas, o parser **acrescenta o sufixo `- Parcela k/n` ao `titulo_original`**
(como o Nubank já faz no texto) para que 2/10 e 3/10 não colidam. A linha `PAGAMENTO DE FATURA`
(valor negativo) quita a fatura anterior e é **ignorada**; outros negativos (estornos) entram.
O cliente envia o conteúdo como texto.

**Itaú (xlsx):** a planilha é um zip; descompactamos com `fflate` e lemos `sharedStrings.xml`
+ `sheet1.xml`. Uma linha é transação quando tem data (serial do Excel em B), descrição (C) e
valor numérico (E); parcela vem em coluna própria (`Parcela k de n` em D). O cliente envia o
arquivo em **base64** (`importador.binario = true`); `parse` decodifica. Valor convertido em
centavos inteiros; negativo = pagamento/estorno (arquivável, ver Fase 11).

### Contas fixas da casa (v3)
Controle das contas recorrentes da casa, em paralelo ao cartão. Modelo análogo a
`cartao`→`fatura`: um template (`conta_fixa`) gera uma ocorrência por mês (`conta_mensal`).

- **Status derivado** `statusContaMensal(conta, hoje)`: `paga_em` → `paga`; senão
  `data_vencimento < hoje` → `vencida`; senão `a vencer`. Pagamento é a única ação manual.
- **`contasDoMes(mesRef, hoje)`**: para cada `conta_fixa` ativa, materializa (find-or-create,
  `onConflictDoNothing`) a `conta_mensal` do mês — `valor = valor_padrao`, `data_vencimento` =
  o `dia_vencimento` dentro de `mesRef` (clamp ao último dia). Lazy e idempotente; **nunca
  sobrescreve** uma ocorrência existente, então o valor editado do mês sobrevive.
- **Totais do mês**: `total` = soma dos `valor_centavos`; `pago` = soma das pagas; `falta` =
  total − pago.
- **Vínculo/dedup**: `conta_fixa.descricao` é única — a importação por CSV (Fase 15) atualiza o
  template existente em vez de duplicar.
- **Divisão das contas (`divisaoConta.ts`)**: pendura na `conta_mensal` (papel da parcela),
  reusando `pessoa` e a mesma mecânica de `divisao` (`sua parte = valor − soma`, "a receber",
  recebido por `recebido_em`, dividir igualmente com `ratear`). Soma das partes ≤ valor.
  A divisão **persiste de um mês para o outro, por proporção** (decisão da Esther — as contas
  variam de valor):
  - `reescalarPartes` (em `rateio.ts`) reescala as partes para um novo valor mantendo a
    proporção, fechando os centavos pelo maior resto (o total nunca passa do valor).
  - **Carry-forward**: ao materializar um mês novo, `contasDoMes` copia a divisão da ocorrência
    anterior, reescalada para o valor do novo mês (`copiarDivisaoParaNovoMes`).
  - **Propagação**: mexer na divisão de um mês reescreve, na mesma proporção, os meses
    **seguintes** que ainda não foram pagos nem tiveram parte recebida (`propagarAdiante`).
  - **Valor do mês muda** (`PUT /api/contas-mensais/[id]`): reescala as partes daquele mês na
    proporção, sem tocar nos outros meses.
  - **A receber por pessoa** (`/pessoas`) soma fatura + contas; nas contas conta as ocorrências
    até o **mês seguinte** ao atual (a do próximo mês já é cobrança planejada), de +2 em diante não.
