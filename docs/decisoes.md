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
| 2026-11-21 | Nuxt 4 (linha 4.6.x) | Versão estável atual; Nuxt 3 chegou ao fim de vida em jul/2026 |
| 2026-11-21 | Driver SQLite: `better-sqlite3` | Síncrono, padrão para Nitro/Node, zero config para app pessoal de um usuário |
| 2026-11-21 | Conexão única via `useDb()` em `server/db/index.ts` | Um só ponto de acesso ao banco para as rotas `server/api/`; liga WAL + foreign keys |
| 2026-11-29 | `categoria.nome` único | Viabiliza seed idempotente (`onConflictDoNothing`) |
| 2026-11-29 | Utilitário de dinheiro em `app/utils/` | É conversão de UI; o servidor só troca centavos inteiros |
| 2026-11-29 | `parseBRL` com matemática inteira (sem float) | Fiel à regra "dinheiro é inteiro em centavos"; evita erro de arredondamento |
| 2026-11-29 | `tsx` para rodar o seed (`pnpm db:seed`) | Runner de TS fora do Nuxt, confiável; devDependency |
| 2026-12-12 | Regras de fatura em `server/utils/` | Lógica de servidor; status derivado na leitura, UI não importa |
| 2026-12-12 | Datas como string `YYYY-MM-DD` + inteiros (sem `new Date` com parsing) | Evita bug de fuso; comparação lexicográfica = cronológica (America/Sao_Paulo) |
| 2026-12-12 | `faturaAberta`/`proximaFatura` recebem `db` por parâmetro | Injeção de dependência: testável contra SQLite em memória |
| 2026-12-12 | UI em CSS puro + tokens (sem framework) | Design cabe em CSS; evita dependência e peso extra no MVP |
| 2026-12-12 | Validação de API escrita à mão (sem lib) | Poucos campos; função pura testável; sem dependência nova |
| 2026-12-12 | Shell com nav inferior; Início/Faturas como stubs | Nav existe desde já; telas completas nas Fases 6 e 7 |
| 2026-12-12 | `typescript` como devDependency direta, fixado em ~6.0.x | Autodetecção do @nuxt/eslint falhava sob pnpm (TS no Vue desligado); typescript-eslint ainda não suporta TS 7 |
| 2026-12-12 | Compra ancorada numa fatura: a API recebe `faturaId` e deriva `cartao_id` dela | Fiel a "o lançamento pertence a uma fatura"; a data da compra não escolhe a fatura |
| 2026-12-12 | Editar compra = apagar e recriar as parcelas (em transação) | Simples e consistente; a nova divisão sempre bate com valor/parcelas atuais |
| 2026-12-12 | `<select>` de cartão na tela Novo lançamento (temporário) | O design pressupõe cartão escolhido na Home; o seletor global chega na Fase 7 |
| 2026-12-12 | FAB "+" global no layout `default` → `/lancamentos/novo` | Porta de entrada para "lançar em 2–3 toques" enquanto a Home é stub |
| 2026-12-12 | Tela Faturas única: `<select>` de cartão + abas por mês, detalhe inline (sem rota `/faturas/[id]`) | Casa com o artboard; o seletor é temporário até a Home (Fase 7) |
| 2026-12-12 | Editar datas da fatura não altera `mes_referencia` | `mes_referencia` é a identidade (único cartão+mês); edição só ajusta fechamento/vencimento (feriados) |
| 2026-12-12 | Pagamento grava `paga_em = hoje` (SP); desfazer grava `null` | Única ação manual; status segue derivado das datas/paga_em |
| 2026-12-12 | Lista de faturas por cartão inclui `totalCentavos` | Evita uma chamada por fatura para montar abas/cards |
| 2026-12-12 | Container único (Podman) em vez de multi-stage | App pessoal; manter devDeps deixa `build`/`db:migrate`/`db:seed` iguais ao dev dentro do container. Tamanho da imagem não é prioridade |
| 2026-12-12 | Migrations + seed no entrypoint, a cada boot | O banco vive num volume; aplicar na subida garante schema pronto sem passo manual. Seed é idempotente |
| 2026-12-12 | SQLite num volume `financas-data` em `/app/.data` | Persiste o banco entre recriações do container; backup = copiar o volume |
| 2026-12-13 | Cartão selecionado é estado global (`useCartaoSelecionado`: `useState` + `localStorage`) | Lembra o último cartão e unifica os `<select>` temporários das Fases 5–6 entre as telas |
| 2026-12-13 | Resumo da Home numa única rota `GET /api/cartoes/:id/resumo` | Evita o cliente juntar 4 chamadas; servidor compõe fatura aberta, limite, próximas e últimos |
| 2026-12-13 | "Últimos lançamentos" é por compra (não por parcela) | Mostra o que a usuária digitou: descrição, categoria, `Nx` e valor total |
| 2026-12-13 | Saudação da Home sem nome ("Olá") | App pessoal sem login; não embutir nome fixo |
| 2026-12-13 | PWA via `@vite-pwa/nuxt` (aprovada) | Torna o app instalável no celular (manifest + service worker) |
| 2026-12-13 | Service worker mínimo (`navigateFallback: null`), offline fora do MVP | Instalabilidade sem servir páginas SSR obsoletas nem cachear dados |
| 2026-12-13 | Ícones gerados de um SVG no repo | Sem depender de ferramenta externa; versionados em `public/` |
| 2026-12-13 | Migrations em produção são passo explícito (`db:migrate`) | Simples primeiro; sem auto-migração em runtime. Deploy em `docs/deploy.md` |
| 2026-12-13 | Importação CSV reusa `compra`/`parcela` (sem tabela nova) | As telas já leem daí; colunas de import nullable, compra manual fica intacta |
| 2026-12-13 | Cada linha do CSV = um lançamento (1 compra + 1 parcela) | O banco já fatiou; importamos só a parcela que caiu nesta fatura, sem reconstruir a compra inteira |
| 2026-12-13 | Dedup por `importacao_chave` UNIQUE (`origem\|titulo_original\|valor\|data`) + `onConflictDoNothing` | Idempotência: reimportar o mesmo extrato não duplica. NULL distinto no SQLite → compras manuais não colidem |
| 2026-12-13 | `descricao` = nome "fantasia" editável; `titulo_original` imutável é o vínculo | Renomear no app sem perder o elo com o CSV; dedup keyed no título original sobrevive ao rename |
| 2026-12-13 | Renomear usa endpoint próprio (`PUT /api/compras/:id/nome`), não `editarCompra` | `editarCompra` recria parcelas; o nome fantasia só altera `descricao` |
| 2026-12-13 | Um parser por banco em `server/utils/importadores/` | Extensível: novo banco = novo arquivo + entrada no registro |
| 2026-12-13 | Fatura-alvo pelo vencimento do extrato, não pela data das linhas | Pré-preenchido do nome do arquivo (`..._YYYY-MM-DD.csv`); find-or-create da fatura daquele mês |
| 2026-12-13 | Em dev, `useDb()` aplica migrations pendentes na 1ª conexão (`import.meta.dev`); produção segue explícita | Evita 500 "no such column" após `git pull` sem `db:migrate`; `import.meta.dev` vira `false` no build, então não roda em runtime de produção |
| 2026-12-13 | Divisão de despesa é "a receber" anexado à parcela; não altera fatura/limite | Ela deve o valor cheio ao cartão; a divisão só rastreia o reembolso de terceiros |
| 2026-12-13 | Divide-se por linha da fatura (parcela), não pela compra | É o que aparece na tela; no barzinho é 1 linha. Sua parte = valor − soma das divisões |
| 2026-12-13 | `pessoa` é cadastro único (nome); `divisao` única em (parcela, pessoa) | Reaproveita pessoas entre despesas (total por pessoa); cada pessoa 1x por linha (edita o valor) |
| 2026-12-13 | Soma das divisões ≤ valor da parcela (validado); recebido derivado de `recebido_em` | Impede dividir mais que a linha; pagamento é a única ação manual, como na fatura |
| 2026-12-13 | "Dividir igualmente" via `ratear` no servidor (resto na 1ª); opção de incluir minha parte | Cálculo de dinheiro numa função única testada; a sobra fica comigo quando entro no rateio |
| 2026-12-13 | Divisão sobrevive à reimportação (anexa à parcela, não recriada no dedup) | Mantém a exigência de não perder a importação; `editarCompra` manual recria parcela e limpa |
| 2026-12-14 | Excluir dívida = soft delete via `compra.arquivada_em` (nullable), não DELETE | Preserva a `importacao_chave`: reimportar o CSV não ressuscita; status derivado como `paga_em`/`recebido_em` |
| 2026-12-14 | Arquiva-se a `compra` inteira, não a parcela isolada | Importado é 1 compra = 1 linha; numa parcelada manual "excluir a dívida" esconde todas as parcelas |
| 2026-12-14 | Arquivada sai de `totalFatura`/`limiteDisponivel`/lançamentos ativos/`totaisPorPessoa` | Corrige o estorno negativo do Nubank ("pagamento recebido") que entrava na fatura e negativava o total |
| 2026-12-14 | Importação do Itaú por xlsx; `fflate` (nova dep, aprovada) p/ descompactar + parse de XML próprio | Evita lib pesada de planilha; o SheetJS não está no registro npm. Parser próprio por banco, pequeno e testável |
| 2026-12-14 | Tipos de importação em `importadores/tipos.ts`; `Importador.binario` marca xlsx | Itaú não depende do Nubank; cliente lê base64 p/ binário e texto p/ CSV |
| 2026-12-14 | Itaú: vencimento detectado na planilha; corpo tem prioridade, senão o detectado | Planilha traz o vencimento (ao contrário do Nubank); menos atrito, sem exigir digitação |
| 2026-12-14 | Valor do xlsx em centavos inteiros (string decimal; fallback arredonda float) | Mantém a regra "dinheiro inteiro"; o `<v>` do Excel às vezes é float cru |
| 2026-12-15 | Toda cor vem de token (CSS vars em `main.css`); modo escuro por `prefers-color-scheme` | O dark mode funciona sem tocar nas telas; segue o SO (sem troca manual nesta fase) |
| 2026-12-15 | Shell adaptativo: sidebar fixa no desktop (≥900px), barra inferior + FAB no mobile | Deixa de ser "o telefone no meio da tela"; ambos no DOM, alternados por media query |
| 2026-12-15 | Cartão-herói da Home tem tokens próprios (`--hero-*`) | Em light é escuro com texto branco; sem token, o dark invertia o fundo e sumia o texto |
| 2026-12-15 | Linha da fatura abre o detalhe (`/lancamentos/[parcelaId]`); ações saem da linha | Elimina o overflow dos 3 ícones em telas estreitas; editar nome e arquivar vivem no detalhe |
| 2026-12-22 | Contas fixas = template `conta_fixa` → ocorrência `conta_mensal`, igual ao par cartão→fatura | Fatura nunca vem da data; aqui também: o mês materializa a ocorrência. Divisão (Fase 16) pendura na `conta_mensal`, como na parcela |
| 2026-12-22 | `contasDoMes` gera a ocorrência do mês (lazy, `onConflictDoNothing`) e nunca sobrescreve a existente | Mesmo padrão de `faturaAberta`; o valor editado do mês (conta que variou) sobrevive à regeração |
| 2026-12-22 | Status da conta do mês derivado: `paga_em` → paga; senão `data_vencimento < hoje` → vencida; senão a vencer | Como `statusFatura`; pagamento é a única ação manual. Dia do vencimento com clamp ao último dia do mês |
| 2026-12-22 | `conta_fixa.descricao` é única = vínculo/dedup da importação e find-or-create | Mesma ideia de `pessoa`/`categoria`; reimportar o CSV atualiza o template em vez de duplicar |
| 2026-12-22 | Import de contas tem módulo próprio (`importarContasFixas.ts`), fora do registro de bancos | O registro `importadores/` produz `compra`/`parcela` de extrato; aqui o alvo é o template `conta_fixa`, formato fixo e único |
| 2026-12-22 | `POST /api/contas/importacao` faz prévia por padrão; só grava com `confirmar: true` | A usuária confere Nova/Atualiza antes de aplicar; o reimport atualiza valor/dia do template, não as ocorrências já materializadas |
| 2026-12-22 | CSV da conta: 3ª coluna é o dia (aceita `25`, `YYYY-MM-DD` ou `DD/MM`); valor pt-BR em centavos | Conta fixa vence num dia do mês, não numa data; tolera formatos comuns de planilha sem exigir normalização manual |
| 2026-12-24 | `contasDoMes` só materializa o mês atual e futuros; meses passados só leem o que existe | Abrir um mês anterior não deve inventar dívidas retroativas (bug da Fase 14 pego na revisão) |
| 2026-12-24 | A leitura do mês mostra ocorrências de contas arquivadas depois; a materialização é que pula arquivadas | Arquivar pausa os próximos meses, não apaga a dívida que já existia naquele mês |
| 2026-12-24 | Divisão da conta persiste **por proporção**, não em reais fixos (escolha da Esther) | As contas variam todo mês; recalcular na proporção evita redividir sempre. `reescalarPartes` com maior resto fecha os centavos |
| 2026-12-24 | Persistência = carry-forward (copia do mês anterior ao materializar) + propagação adiante (reescreve meses seguintes não pagos/sem recebido) ao editar | "Salva de um mês para o outro" cobrindo tanto meses ainda não criados quanto os já abertos ao navegar |
| 2026-12-24 | `divisao_conta` espelha `divisao` (centavos por ocorrência), sem coluna de proporção | A proporção é derivada do valor da ocorrência no momento; mantém a UI/mecânica idêntica à do cartão, a reescala cuida da variação |
| 2026-12-24 | `PUT /api/contas-mensais/[id]` reescala as partes na proporção ao mudar o valor (mesma transação) | O valor do mês muda sozinho; a divisão acompanha sem a usuária redividir, e a soma nunca passa do novo valor |
| 2026-12-24 | "A receber" de contas por pessoa conta só ocorrências até o mês atual | Meses futuros pré-materializados (abas +1/+2) não são dívida ainda; evita inflar o total no `/pessoas` |
| 2026-12-24 | Build no GitHub Actions + deploy no k3s do `svr01` via GHCR (não builda no cluster) | Infra multi-projeto única (repo `svr01`); imagem buildada aqui, cluster só puxa. Em k8s: PVC `local-path` RWO, 1 réplica, `Recreate` (SQLite = escritor único) |
| 2026-12-24 | Em k8s o app fica exposto público, sem proteção na borda (escolha da Esther) | Reverte "proteção no nível de acesso/proxy" de 2026-11-20. Sem login em leitura nem escrita; o host entra em logs públicos de Certificate Transparency (TLS), então bots acham sem precisar do link. Proteger depois = basic auth no ingress (1 middleware) |
| 2026-12-25 | Parser do Banco Inter (CSV): parcela vem na coluna "Tipo" e vai pro `titulo_original` como `- Parcela k/n` | Data é sempre a da compra original; sem o sufixo, 2/10 e 3/10 (mesmo nome/valor/data) colidiriam na dedup. Reaproveita `camposCsv`/`parseValorBR` do Nubank |
| 2026-12-25 | Inter: linha `PAGAMENTO DE FATURA` (negativa) é ignorada na importação; outros negativos (estornos) entram | O pagamento quita a fatura anterior, não é lançamento desta; negativá-la-ia o total. Estorno continua arquivável (Fase 11) |
| 2026-12-25 | Relatório por pessoa reusa os filtros das funções de total (`lancamentosDaPessoa`/`...Conta` ao lado de `totaisPorPessoa`/`...Contas`) | O total do relatório tem de bater com o da lista de pessoas; manter filtro e item juntos evita divergência |
| 2026-12-25 | Imagem do relatório em Canvas 2D nativo + Web Share API, sem dependência nova | CLAUDE.md pede não adicionar dep sem perguntar; o relatório é layout simples (lista + total), não precisa de html-to-image. Share nativo manda direto pro WhatsApp etc., com fallback de download |
| 2026-12-25 | "A receber" de contas por pessoa passa a incluir o **mês seguinte** (não só o atual); +2 em diante continua fora (escolha da Esther) | Revê a linha de 2026-12-24: a conta do próximo mês já é cobrança que a pessoa planeja. Vale na lista `/pessoas` e no relatório (mesma função de total); `mesSeguinte` em `datas.ts` |
| 2026-12-25 | Linha "Você" na lista de pessoas = tudo que devo líquido (faturas+contas em aberto − a receber), escolha da Esther | Ela queria saber o próprio saldo, não só o que recebe. "Devo" usa faturas/contas **não pagas** (inclui compras não divididas); "a receber" é o mesmo total do topo. Não vira `pessoa` no banco (dono implícito), só soma na tela |
| 2026-12-25 | Postgres adicionado ao `compose.dev.yaml`; app continua em SQLite | Pedido da Esther: migrar os dados para Postgres. Cópia via `scripts/sqlite-para-postgres.ts` → SQL carregado com `psql` (sem driver/dep nova). Portar o app (queries sync→async) fica para uma decisão à parte |
| 2026-12-25 | Toda a lógica do app migra para uma API em Laravel Rust (`api/` no monorepo); Nuxt vira só frontend (escolha da Esther) | Tira a lógica do Nitro/TS e põe numa API própria sobre Postgres. Mesmo contrato (`/api/**`, JSON camelCase, status) para o front não mudar de URL |
| 2026-12-25 | Laravel Rust é beta 0.x; migração só para ambiente de dev por enquanto | A doc alerta "breaking changes before 1.0"; produção (k3s) reavalia depois. Versão fixada no `Cargo.toml` |
| 2026-12-25 | Schema é das migrations do Laravel Rust; dados entram por script só-dados (ids preservados + `setval`) | Um dono do DDL. As tabelas `users/sessions/queue` do scaffold ficam sem uso. Corte único (não rota a rota) |
| 2026-12-25 | Integração dev = Nitro do Nuxt faz proxy de `/api/**` → serviço `api` (porta interna) | URLs relativas e SSR seguem sem CORS; API fica interna (coerente com "sem login") |
| 2026-12-25 | Validações portadas como funções puras sobre `Value` + `abort_with(400)` (não `#[validate]`) | `#[validate]` daria 422; manter 400 e as mensagens em português preserva o contrato do front |
| 2026-12-25 | `i64` uniforme em todas as colunas inteiras (decodifica/liga `int4`); dinheiro segue centavos | Evita casts por coluna; `SUM(int)` volta `int8`. `::bigint` nos somatórios é explícito/inócuo |
| 2026-12-25 | `insert_returning_id()` não funciona em `db::query!` cru (volta `None`); usar `... RETURNING id` + `.scalar()` ou `.insert_returning_as` | Descoberto nos testes de setup; o método é do builder, não do SQL cru |
| 2026-12-26 | Importador do Itaú (.xlsx) usa a crate `calamine`; base64 decodado à mão | Única dep nova (traz zip/quick-xml/flate2 transitivos); evita 2ª dep só p/ base64. Substitui o fflate+XML-regex do TS |
| 2026-12-26 | Virada do proxy em dev via middleware `server/middleware/api-proxy.ts` gated por `API_PROXY_TARGET` (não `routeRules`) | Middleware roda antes dos handlers ⇒ vence `server/api/**` de forma determinística (dev e prod); desligado = fallback Nitro/SQLite; reversível por 1 linha |
| 2026-12-26 | Relatório por pessoa ordena itens no banco com `COLLATE "pt-BR-x-icu"` (UNION ALL dos dois lançamentos) | Espelha `localeCompare(…, 'pt-BR')` do TS; bytewise reordenaria títulos em CAIXA ALTA vs. minúsculas. Listas simples seguem `COLLATE "C"` (= BINARY do SQLite) |
| 2026-12-26 | Remove o backend TS/SQLite do Nitro (`server/api`, `server/db`, `server/utils`, Drizzle, better-sqlite3, script de corte, `app.sqlite`) | Migração R0–R9 validada em dev; a API Rust/Postgres passa a ser o único backend. O Nitro vira só frontend e o proxy de `/api` fica incondicional. Vitest fica só p/ front. Recuperável no histórico |
| 2026-12-26 | k3s: duas imagens (`finance` front + `finance-api` Rust), dois apps no svr01, Postgres **externo ao cluster** (na VPS, fora do k8s), Rust em produção (QA valida antes) | Front/API stateless no cluster (sem StatefulSet/PVC/Secret, que o RBAC de qa não cria). Postgres 1 servidor/2 bancos reaproveita a VPS (BRL/SP), ao custo de a Esther ser DBA. Plano em `plano.md` (fases K*) |
| 2026-12-26 | API usa `middleware.trust_hosts(["*"])` em `app.rs` (desliga o TrustHosts) | Em `production` o TrustHosts bloqueia (400) hosts fora do confiável e usa `request::origin`, que honra o `X-Forwarded-Host` do Traefik (domínio público) quando o `TrustProxies` confia no peer — incerto em k3s. Confiar em todos é seguro: API é ClusterIP sem ingress e não gera URLs absolutas; o proxy do front é o único cliente. Em `local`/`testing` o middleware já é no-op |
| 2026-12-26 | initContainer da API roda `api migrate --seed --force` | `migrate` exige `--force` em produção (não-interativo); `--seed` aplica o seeder das 6 categorias (idempotente). Valida schema a cada deploy; em banco já migrado é no-op |
| 2026-12-28 | Reverte o "Postgres externo": Postgres volta para **dentro do cluster** (app `finance-postgres`, 1 por namespace, Deployment `Recreate` + PVC `local-path` + Service + CronJob de backup; imagem fixa `postgres:17-alpine`) | A VPS só tem k3s/containerd, sem podman/quadlet; rodar no host exigia `pg_hba`/ufw e a Esther como DBA. Dentro do cluster tudo é `kubectl`/kustomize. Pod→banco por `finance-postgres:5432`; senha no Secret `finance-secrets` (compartilhado com a API). Estado num PVC preso ao nó, mitigado por `pg_dump` diário. Detalhe no `svr01/docs/decisoes.md` |
| 2026-12-28 | **Reverte "sem login" (2026-11-20) e "sem multiusuário"**: o app passa a ter login/logout e **multiusuário com dados separados por usuário** (escolha da Esther) | Ela quis login, esqueci-senha e dados por pessoa. Muda o núcleo do produto; toca o modelo de dados inteiro. Também revê o "público sem auth em k8s" (2026-12-24): tudo fica atrás do login |
| 2026-12-28 | Auth por **cookie de sessão** (SPA same-origin), handlers de auth em `/api/**` devolvendo JSON (sem Inertia/Redirect) | Casa com o proxy do Nuxt e o contrato atual. Grupo `api` ganha `EncryptCookies`+`StartSession`+`PreventRequestForgery` (era stateless). `attempt` com throttle 5/min; `logout_current_device` (celular+desktop); guest em rota JSON → 401 (o front roteia p/ `/login`) |
| 2026-12-28 | Posse só em **3 raízes** (`cartao`, `pessoa`, `conta_fixa`) com `user_id`; derivadas herdam por FK | Lido das migrations: fatura/compra→cartao, parcela→compra, divisao→parcela, conta_mensal→conta_fixa, divisao_conta→conta_mensal. `categoria`/`importadores` seguem globais. Menos churn; checagem de posse no handler (join até a raiz), outro dono → **404** (não 403, não revela existência) |
| 2026-12-28 | `user_id` entra **nullable + `CHECK (... NOT NULL) NOT VALID`** (Postgres) nas 3 raízes | As linhas atuais (do corte SQLite) ficam órfãs e passam; todo INSERT novo sem dono é barrado — um insert esquecido não vira linha invisível. Depois da adoção dá p/ `VALIDATE` |
| 2026-12-28 | Uniques globais viram compostos por dono: `pessoa.nome`→`(user_id,nome)`, `conta_fixa.descricao`→`(user_id,descricao)`; `compra.importacao_chave`→`(cartao_id,importacao_chave)` | Senão B colide com/enxerga o de A. `categoria.nome` segue global (referência). Find-or-create de pessoa/conta_fixa escopado por `user_id`; `ON CONFLICT` no par |
| 2026-12-28 | Contas criadas **só por comando** (`usuario:criar`/`usuario:senha`); dados atuais adotados por `dados:adotar <email>` (idempotente) | Uso pessoal: sem cadastro público nem convite. A adoção é explícita (não efeito de "ser o primeiro") e idempotente; `pg_dump` do `api_dev` antes de rodar em produção |
| 2026-12-28 | Esqueci-senha por **Resend** (Fase 2), link para `FRONT_URL` (env), envio `send_background` | O framework não tem SMTP nativo; Resend usa só API key. URL do reset nunca do Host (`trust_hosts(["*"])` permitiria envenenar). `send_background` dispensa worker e não revela quais e-mails existem. Segredos no Secret do `svr01` |
