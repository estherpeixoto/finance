# Plano de implementação

Uma fase por sessão. Comece em plan mode e marque o checkbox ao concluir.

## Fase 1 — Setup
- [x] Projeto Nuxt + TypeScript
- [x] Drizzle + SQLite, scripts `db:generate` / `db:migrate`
- [x] Vitest configurado
- [x] Lint
- [x] Atualizar a seção "Comandos" do `CLAUDE.md`

## Fase 2 — Schema
- [x] Tabelas de `docs/modelo-dados.md`
- [x] Seed de categorias
- [x] Utilitário de dinheiro: `formatarBRL(centavos)` e `parseBRL(texto)` com testes

## Fase 3 — Regras de fatura (testes primeiro)
- [x] Funções puras de data: próxima ocorrência de um dia do mês, último dia do mês
- [x] `statusFatura(fatura, hoje)`
- [x] `faturaAberta(cartaoId, hoje)`
- [x] `proximaFatura(fatura)`
- [x] Casos de teste: hoje = dia do fechamento, virada de ano, dia 31, fevereiro

## Fase 4 — Cartões
- [x] API: listar, criar, editar
- [x] Tela Cartões (lista + formulário)

## Fase 5 — Lançamentos
- [x] `criarCompra` com divisão das parcelas (resto na parcela 1), em transação
- [x] API: criar, editar, excluir compra
- [x] Tela Novo lançamento (foco no valor, fatura aberta pré-selecionada, data em "Mais opções")

## Fase 6 — Faturas
- [x] API: faturas por cartão, detalhe com parcelas, marcar/desmarcar paga, editar datas
- [x] Tela Detalhe da fatura (abas por mês)

## Fase 7 — Tela inicial
- [x] Seletor de cartão (lembrar o último usado)
- [x] Card da fatura aberta, limite disponível, próximas 3 faturas, últimos lançamentos
- [x] Botão "+"

## Fase 8 — PWA e deploy
- [x] `@vite-pwa/nuxt`, manifest, ícones
- [x] Revisão a 390px
- [x] Deploy (instância própria, protegida no proxy/acesso) — documentado em `docs/deploy.md`

---

# v2

## Fase 9 — Importação de fatura por CSV (Nubank)
- [x] Campos de import na `compra` (`origem`, `titulo_original`, `importacao_chave` UNIQUE) + migration
- [x] Parser por banco em `server/utils/importadores/` (Nubank; extensível) + testes
- [x] `importarLancamentos` idempotente (dedup por `importacao_chave`) + testes
- [x] API: `POST /api/importacoes`, `GET /api/importadores`, `PUT /api/compras/[id]/nome`
- [x] Tela `importar.vue` + editar nome "fantasia" na fatura (mantendo o vínculo original)

## Fase 10 — Divisão de despesas (quem me deve)
- [x] Tabelas `pessoa` e `divisao` (único parcela+pessoa) + migration `0002`
- [x] `ratear` + validação + lógica `divisao.ts` (criar/editar/remover, recebido, dividir igual, totais) + testes
- [x] API: pessoas (lista/cadastro/resumo), divisões por parcela (get/post/igual), `divisoes/[id]` (put/delete/recebimento)
- [x] `lancamentosDaFatura` devolve `aReceberCentavos`/`divididoCentavos` por linha
- [x] Telas: `/lancamentos/[parcelaId]/dividir`, `/pessoas`, selo + botão dividir na fatura
- [x] Divisão sobrevive à reimportação do CSV (teste)

## Fase 11 — Arquivar lançamento (soft delete)
- [x] Coluna `compra.arquivada_em` (nullable) + migration `0003`
- [x] `arquivarCompra` + excluir arquivadas de `totalFatura`, `limiteDisponivel`, `lancamentosDaFatura`, `ultimosLancamentos`, `totaisPorPessoa`; nova `lancamentosArquivadosDaFatura`
- [x] API: `PUT /api/compras/[id]/arquivamento`; detalhe da fatura devolve `lancamentosArquivados`
- [x] Tela: ação arquivar por linha + seção "Arquivados" (recolhível, com desarquivar)
- [x] Arquivado não ressuscita na reimportação do CSV (teste) + caso do estorno negativo

## Fase 12 — Importação do Itaú (planilha xlsx)
- [x] `fflate` para descompactar o xlsx; tipos compartilhados em `importadores/tipos.ts`
- [x] Parser `itau.ts` (puro/testável): sharedStrings + sheet, data-serial do Excel, coluna de
  parcela, valor decimal em centavos, vencimento detectado da planilha + fixture + testes
- [x] Registro com `binario: true`; `/api/importadores` expõe `binario`; a API resolve o
  vencimento (corpo ou detectado) e devolve o usado
- [x] Tela: lê base64 para bancos binários, vencimento opcional no Itaú, mostra o vencimento

## Fase 13 — Remodelação visual + versão desktop
- [x] Sistema de design em `main.css`: tokens (superfícies, texto, acento, status, erro, herói,
  espaçamento, raios, sombra) + **modo escuro** por `prefers-color-scheme`; fim do `--largura-app` fixo
- [x] Shell responsivo (`default.vue`): sidebar fixa no desktop (≥900px), barra inferior + FAB no mobile;
  `cheio.vue` vira painel central no desktop
- [x] Detalhe do lançamento: `GET /api/parcelas/[id]` + página `lancamentos/[parcelaId]/index.vue`
  (descrição editável, divisão, arquivar/desarquivar)
- [x] Linha de lançamento clicável (→ detalhe), só valor + chevron à direita, descrição truncada:
  fim do overflow dos 3 ícones (edição de nome e arquivar migraram para o detalhe)
- [x] Telas polidas com os tokens e grids no desktop (Home e Faturas em 2 colunas, Cartões em 2 colunas)
- [x] Verificação: lint + 99 testes verdes; E2E claro/escuro em mobile (360/390) e desktop (1280);
  overflow medido 0 em 320/360/390

---

# v3 — Contas fixas da casa

## Fase 14 — Contas fixas (núcleo + tela)
- [x] Tabelas `conta_fixa` (template, descrição única) e `conta_mensal` (ocorrência do mês) + migration `0004`
- [x] `contaFixa.ts`: `statusContaMensal` (puro), `dataVencimentoNoMes`, `contasDoMes` (geração lazy, idempotente, não sobrescreve valor editado), `totaisDoMes` + validação + testes
- [x] API: `GET /api/contas?mes=`, `GET/POST /api/contas-fixas`, `PUT /api/contas-fixas/[id]` (editar) + `/arquivamento`, `PUT /api/contas-mensais/[id]` (valor) + `/pagamento`
- [x] Tela `/contas`: abas de mês, resumo (total/pago/falta), lista com status e marcar paga, editar valor do mês, form "Nova conta"; item "Contas" na navegação
- [x] Verificação: lint + testes verdes; endpoints e tela conferidos no app

## Fase 15 — Importar contas (CSV)
- [x] Parser `descricao;valor;data_vencimento` em `server/utils/importarContasFixas.ts` (dia aceita `25`, `YYYY-MM-DD` ou `DD/MM`) + testes
- [x] `POST /api/contas/importacao` idempotente (vínculo/dedup por `descricao`; atualiza valor/dia do template); prévia sem `confirmar`, grava com `confirmar: true`
- [x] Tela `contas/importar.vue` (arquivo CSV ou colar, prévia Nova/Atualiza, confirmar); `/contas` vira `contas/index.vue` + link "Importar"
- [x] Verificação: lint + testes verdes; prévia/confirmação/erro conferidos no app

## Fase 16 — Divisão das contas (persistente mês a mês)
- [x] Tabela `divisao_conta` (fk → `conta_mensal`, reusa `pessoa`; único conta+pessoa) + migration `0005`
- [x] Lógica `divisaoConta.ts` espelhando `divisao.ts` (sua parte / a receber / recebido / dividir igual) + testes
- [x] Persistência por **proporção** (decisão da Esther): `reescalarPartes` (maior resto); carry-forward copia do mês anterior reescalando p/ o novo valor; `propagarAdiante` atualiza meses seguintes não pagos; editar o valor do mês reescala as partes
- [x] API (`/api/contas-mensais/[id]/divisoes…`, `/api/divisoes-conta/[id]…`) + tela `contas/[contaMensalId]/dividir.vue`; `sua parte`/`a receber` na lista do mês e somados no `/pessoas`
- [x] Verificação: lint + 137 testes verdes; divisão/carry-forward/reescala/resumo conferidos no app

## Fase 17 — Relatório por pessoa + imagem compartilhável
- [x] `lancamentosDaPessoa` (cartão) e `lancamentosContaDaPessoa` (contas) com os mesmos filtros das funções de total; `relatorioPessoa.ts` junta e agrupa por mês + testes
- [x] `GET /api/pessoas/[id]/lancamentos` (400 id inválido, 404 pessoa inexistente)
- [x] `pessoas.vue` → `pessoas/index.vue` (itens viram link); `pessoas/[id].vue` com total, grupos por mês e botão "Compartilhar como imagem"
- [x] `app/utils/relatorioImagem.ts`: render em Canvas 2D nativo (sem dependência) → PNG via Web Share API (fallback download); só dados da própria pessoa
- [x] Minha linha "Você" na lista (`meuResumo.ts` + `GET /api/pessoas/eu`): líquido = faturas não pagas + contas (até o mês seguinte) não pagas − a receber de todos
- [x] Verificação: lint + 150 testes verdes; API/reconciliação do total (6 pessoas + minha linha)/rotas/tela conferidas no app; imagem PNG conferida em render headless (corte, sem overflow, "Total a pagar")
- [ ] Verificação pendente: **compartilhamento nativo** (`navigator.share` com arquivo) no celular via QA — exige HTTPS

---

# Migração da lógica para API em Laravel Rust (escopo: dev)

Tira o domínio do Nuxt/Nitro e coloca numa API em **Laravel Rust** (Postgres), com o
Nuxt como só frontend. Detalhes e armadilhas em `docs/decisoes.md` e no plano aprovado.

## Fase R0 — Estabilizar a branch
- [x] Commits separados do trabalho em andamento (features) e da infra Postgres

## Fase R1 — Fundação da API (`api/`)
- [x] Imagem de toolchain (Rust 1.99 + Node + Git + CLI Laravel) e `api/Containerfile.dev`
- [x] Scaffold `laravel new api --rust` (Laravel Rust 0.5, feature `database-postgres`)
- [ ] Serviço `api` no `compose.dev.yaml` (DATABASE_URL → Postgres; porta interna; bind 0.0.0.0)

## Fase R2 — Migrations + corte de dados
- [x] 10 migrations espelhando o schema atual (snake_case; `criado_em` text UTC; FKs/cascade; únicos)
- [x] `cargo run -- migrate` aplica no Postgres; `id` vira `bigint` + sequence (insert sem id ok)
- [x] Script `scripts/sqlite-para-postgres.ts` vira **só dados**; cópia validada (contagens/somas batem)

## Fase R3 — Domínio puro + validações
- [x] `datas` (aritmética própria) e `rateio` (f64, paridade com o JS) + testes portados
- [x] Validações (cartão, compra, fatura, divisão, conta fixa) como funções puras sobre `Value` + `abort_with(400)` (mantém mensagens/status; sem `#[validate]`)
- [x] Slice vertical `cartoes` (index/store/update/resumo) + `fatura.rs` provado contra Postgres (30 testes verdes)

## Fase R4 — Fatura / compra / divisão
- [x] Queries analíticas em SQL cru (`db::query!`): total, limite, lançamentos, totais por pessoa
- [x] Transações para criar/editar compra e dividir; `FOR UPDATE` nas checagens soma≤valor + testes
- [x] Handlers + rotas: `/categorias`, `/compras*`, `/faturas*`, `/parcelas*`, `/divisoes*`, `/cartoes/{id}/faturas`
- [x] Seeder idempotente das 6 categorias fixas (`database/seeders`)
- [x] 36 testes verdes (compra parcelada, resto na 1ª parcela, 400 cat/fatura, arquivar+pagar, divisão CRUD, dividir igual)

## Fase R5 — Contas fixas / divisão de conta / meuResumo / relatório
- [x] `contasDoMes` (materialização lazy + carry-forward), reescala/propagação, totais + testes
- [x] Domínio: `conta_fixa`, `divisao_conta`, `meu_resumo`, `relatorio_pessoa`, `importar_contas_fixas`
- [x] Handlers + rotas: `/contas`, `/contas/importacao`, `/contas-fixas*`, `/contas-mensais*`, `/divisoes-conta*`, `/pessoas*`
- [x] 81 testes verdes (contaFixa, divisaoConta — carry-forward/propagação/congelamento —, meuResumo, relatorioPessoa, importarContasFixas, + smoke HTTP)
- Rotas HTTP da fase R7 já saem prontas aqui e na R4; R7 vira só a conferência final do mapa de status
- Ordenação: listas simples usam `ORDER BY ... COLLATE "C"` (= BINARY do SQLite, fiel). O relatório por pessoa ordena os itens por `descricao COLLATE "pt-BR-x-icu"` no banco (= `localeCompare(…, 'pt-BR')` do TS). Única divergência consciente: o desempate de `/pessoas/resumo` fica bytewise (o TS usa `localeCompare` sem fixar locale — só desempata empates exatos de total)

## Fase R6 — Importadores
- [x] Nubank, Inter (BOM!), contas fixas; dedup `importacao_chave` byte-idêntica + testes
- [x] Núcleo `importar_lancamentos` (compra+parcela por linha, idempotente) + `/importacoes`, `/importadores`
- [x] Parsers portados sem regex (hand-port de `parseValorBR`/`camposCsv`/parcela k/n); BOM removido explicitamente
- [x] **Itaú (xlsx)**: portado com a crate `calamine` (lê zip+XML+shared strings). Serial de data do Excel, valor via centavos, parcela "X de Y" em coluna própria, vencimento detectado na planilha. base64 decodado à mão (sem 2ª dep). Fixture sintética `tests/fixtures/itau-exemplo.xlsx`.
- Chave de dedup do Itaú **não inclui o número da parcela** (como no TS) — possível colisão entre parcelas da mesma compra/data; anotado p/ Esther decidir (R9).

## Fase R7 — Rotas HTTP (as 42)
- [x] Handlers por recurso (CRUD + sub-recursos p/ arquivamento/pagamento/recebimento); mapa de erros/status
- [x] Paridade conferida: 42/42 endpoints do Nitro batem com `routes/api.rs` (mesmos métodos) + `/version`. Status especiais (201/204/400/404/409) cobertos pelos testes de R4–R6

## Fase R8 — Integração
- [x] Proxy `/api/**` do Nuxt → `api`; app rodando ponta a ponta no compose
- [x] Serviço `api` no `compose.dev.yaml` (Containerfile.dev, `SERVER_HOST=0.0.0.0:8000`, `DATABASE_URL`→`api_dev`, porta interna)
- [x] Virada via middleware `server/middleware/api-proxy.ts` (gated por `API_PROXY_TARGET`): roda ANTES dos handlers, então o proxy vence `server/api/**`; desligado = Nitro/SQLite
- [x] Verificado ponta a ponta: `:3000/api/*`→Rust; `api` parado ⇒ 502 (sem fallback silencioso); `/api` sem CSRF (grupo `api`) e TrustHosts off em `local`; UI lê `message` (fallback de `statusMessage`)

## Fase R9 — Verificação e virada
- [x] Diff de contrato (JSON de todos os GET) + replay de escrita nas duas APIs; virar o proxy
- [x] Contrato: 137/137 GETs read-only byte-idênticos (Rust/Postgres vs Nitro/SQLite); 11/11 GETs que materializam idênticos (ignorando ids de sequência)
- [x] Dedup em dado real: re-import do `fatura-inter-2027-01.csv` pela API Rust → `importados:0, duplicados:14` (chave byte-idêntica à gravada pelo TS; nenhuma linha nova)
- [x] `cargo test` 111 verdes · `pnpm test` 150 verdes · `pnpm lint` ok · `pnpm build` ok (sem a env)
- [x] `api_dev` e SQLite com contagens iguais nas 10 tabelas; a virada é reversível (comentar `API_PROXY_TARGET`)
- Diferença consciente de formato de erro: Nitro envia `{error,statusCode,statusMessage,message,stack}`, Rust envia `{message}` — a UI usa `statusMessage ?? message`, então ambos funcionam; status iguais

---

# Infra — subir no k3s (fases K*)

Alvo: VPS Hostinger/SP single-node (k3s + Traefik + cert-manager), manifests no repo
`svr01`. Decisões fixadas: **Rust vai a produção** (QA é só o teste-antes); **Postgres
dentro do cluster** (app `finance-postgres`, uma instância por namespace: Deployment
single-replica `Recreate` + PVC `local-path` + Service ClusterIP + CronJob de `pg_dump`
diário; imagem fixa `postgres:17-alpine` pela ICU `pt-BR-x-icu`); **frontend e API
stateless**; **três apps** `apps/finance-front`, `apps/finance-api` e `apps/finance-postgres`
(o monólito SQLite legado `apps/finance` fica intocado em produção até K4); **duas imagens**
GHCR (`finance` = front, `finance-api` = Rust; o Postgres usa imagem pública). Conexão
pod→banco via `DATABASE_URL` (Secret `finance-secrets`) para `finance-postgres:5432/finance`.
Divisão: eu produzo Containerfiles/manifests/CI/scripts; comandos no cluster (subir o
Postgres, criar o Secret, `promote.sh`) são executados pela Esther.

## Fase K0 — repo finance: imagens + CI ✅
- [x] `api/Containerfile` de produção (multi-stage release; runtime bookworm-slim; `api serve`)
- [x] `.dockerignore`/`.containerignore`: excluir `api/` do build do front; `api/.dockerignore`+`.containerignore` (sem `target`/`.env`)
- [x] `build.yml`: duas imagens (front + api) e `deploy-qa` disparado por app
- [x] Branches `develop` e `main`; README reescrito (sem o script apagado)

## Fase K1 — validar a imagem em modo produção, local ✅
- [x] Imagem release builda (154 MB, `bookworm-slim`) e serve em `APP_ENV=production`/`APP_DEBUG=false`. Conferidos: `/up`=200, 404=`{"message":…}` (JSON mesmo com debug off), categorias (seed), POST cartão=201 camelCase, validação=400 `{message}`, import Nubank ponta a ponta (importados:3) + reimport idempotente (duplicados:3). Dump restaura limpo no PG17. `APP_KEY` via `api key:generate --show`.
- [x] **TrustHosts**: liga em `production` e bloqueia (400 HTML) todo host fora do confiável. O proxy do Nitro (h3) descarta o `Host` do navegador (manda `finance-api:8000`), mas o `TrustHosts` usa `request::origin`, que honra `X-Forwarded-Host` (o Traefik injeta o domínio público) quando o `TrustProxies` confia no peer — e o default do peer em k3s (10.42.x) é incerto. **Fix: `middleware.trust_hosts(["*"])` em `app.rs`** (API é ClusterIP sem ingress e não gera URLs absolutas; o proxy é o único cliente). Robusto e sem depender de `APP_URL`/`TrustProxies`. `/up` é isento (probes OK).
- [x] `api migrate` **precisa `--force`** em produção (não-interativo); tem `--seed`. Comando do initContainer: **`api migrate --seed --force`** (14 migrations + seed → 6 categorias, idempotente).

## Fase K2 — Postgres in-cluster + manifests + ensaio no kind
- [ ] (svr01) `apps/finance-postgres`: Deployment `Recreate` + PVC `local-path` + Service ClusterIP `finance-postgres:5432` + CronJob de `pg_dump`; imagem `postgres:17-alpine` com ICU `pt-BR`
- [ ] (svr01) `apps/finance-api`: Deployment stateless + Service ClusterIP:8000 (sem ingress); initContainer `api migrate --seed --force`; env `APP_ENV=production`, `APP_DEBUG=false`; `APP_KEY`/`DATABASE_URL` por Secret
- [ ] (svr01) `apps/finance-front`: Deployment + Service + Ingress `qa.financas.ritualcore.com.br` + redirect; env `API_PROXY_TARGET=http://finance-api:8000` (default do middleware é `127.0.0.1:8000`, quebra no pod); probes fora de `/`, API em `/up`
- [ ] `DATABASE_URL`/`APP_KEY` por Secret `finance-secrets` (mesmo Secret guarda a `POSTGRES_PASSWORD`); limites de RAM enxutos
- [ ] Buildar/rodar a imagem do **front** (`Containerfile` raiz, não buildada desde a remoção do backend) e testar o proxy ponta a ponta até a API (`/` e `/api/**` com headers de navegador + `X-Forwarded-*`)
- [ ] Ensaio no lab `kind`

## Fase K3 — deploy automático em QA
- [ ] Secret `finance-secrets` no ns `qa` (à mão, kubeconfig admin) + subir o `finance-postgres`
- [ ] Push em `develop` → 2 imagens → `deploy-qa` dos 2 apps → validar ponta a ponta em `qa.financas...` (TLS + dados sintéticos)

## Fase K4 — produção
- [ ] Secret no ns `production` + `finance-postgres`; `promote.sh` dos 2 apps (começa do zero: seed + re-import)
- [ ] Ingress `financas.ritualcore.com.br`; aposentar o monólito legado `apps/finance`
- [ ] Backup: o CronJob do `finance-postgres` já faz `pg_dump` diário (copiar o PVC pra fora do nó)

## Fase A — Login/logout + multiusuário (reverte "sem login"/"sem multiusuário")

Decisões em `docs/decisoes.md` (2026-12-28). Posse nas 3 raízes, derivadas por FK, 404 para
outro dono. **Fase A1 = login/logout + isolamento (backend)**; **A2 = esqueci-senha (Resend)**;
front junto.

### A1 — backend (API) ✅
- [x] Migration `add_multiusuario`: `user_id` nullable (+ `CHECK NOT VALID`) em `cartao`/`pessoa`/`conta_fixa`; uniques compostos (`pessoa`, `conta_fixa`, `compra` por cartão)
- [x] Sessão no grupo `api` (`EncryptCookies`+`StartSession`+`PreventRequestForgery`); `auth.rs` (`POST /login`, `POST /logout`, `GET /me`); todas as rotas de domínio atrás de `Authenticate`
- [x] `posse.rs` (checagem por raiz, 404) + escopo por `user_id` em todo handler e nos agregados/find-or-create do domínio
- [x] Comandos `usuario:criar`, `usuario:senha`, `dados:adotar`
- [x] Testes: `auth`, `guard_401` (todas as rotas → 401), `isolamento` (A/B, ids na URL e no corpo, mesmos nomes, sem vazamento) + todos os existentes migrados para `acting_as`/`user_id`. Suíte verde

### A1 — frontend (Nuxt) ✅ (código + validado no stack via curl; falta clicar na UI num navegador)
- [x] `api-proxy.ts`: força `accept: application/json` em `/api/**` (h3 mescla sobre os headers repassados; cookie/Sec-Fetch-* seguem)
- [x] `pages/login.vue` (layout `cheio`, público) + `composables/useAuth.ts` (`entrar`/`sair` com reload que zera estado)
- [x] `middleware/auth.global.ts`: guest → `/login` via `useRequestFetch()` (repassa cookie no SSR); só redireciona em 401 (5xx/rede não é guest)
- [x] **SSR sem vazar sessão:** o cookie no SSR vai por `useRequestFetch()` em cada página (escopado por requisição) — os reads que rodam no SSR (`await` de topo + `watch(…,{immediate})`) usam `const api = useRequestFetch()`; os `useFetch` já repassam cookie sozinhos; mutações (clique) seguem com `$fetch` cru. **Nada de reescrever o `$fetch` global no SSR** (processo Node é compartilhado → requisições concorrentes trocariam cookie)
- [x] **Plugin `plugins/api.client.ts`** (só cliente, seguro): envolve o `$fetch` global p/ tratar 401 → limpa `cartaoSelecionado` + reload p/ `/login`. `/api/me` e `/api/login` ficam de fora (guard/tela cuidam)
- [x] `login.vue` distingue 422 de credencial errada × throttle (ambos no campo `email`, msg do framework em inglês)
- [x] Botão Sair (sidebar desktop + barra inferior mobile)
- [x] Service worker (`@vite-pwa/nuxt`) conferido: `navigateFallback: null`, sem `runtimeCaching`, `globPatterns` sem JSON → **não cacheia `/api`** nem SSR; nada vaza entre donos
- [x] **Validado no stack** (containers one-off `api_e2e`, sem tocar no `api_dev`): `eslint`+`nuxt build` verdes; fluxo real pelo :3000 com `Sec-Fetch-Site: same-origin` — login A/B, `/api/me`, SSR `/pessoas` mostra só o dono, logout→401; **40 SSR concorrentes (20 A + 20 B): 0 vazamento** (cada um só vê o seu marcador); esqueci→link no log aponta p/ `FRONT_URL` (email percent-encoded)→redefinir→login com senha nova ok, senha antiga 422. (`nuxt typecheck` precisa de `vue-tsc`, que é dep nova — não rodado)

### A1 — ensaio da adoção (antes de qualquer `compose up`/produção) ✅
- [x] `pg_dump` do `api_dev` → `/home/esther/finance-backups/api_dev-*.sql` (48K); clone `api_ensaio`; `migrate` (1 migration), `usuario:criar`, `dados:adotar` = 5 cartões/6 pessoas/4 contas, 2ª adoção = 0/0/0; **zero `user_id` NULL**, contagens intactas (69 compras, 12 contas-mês), tudo do usuário 1. Clone removido; `api_dev` intocado
- [ ] **Passo final da Esther** (migra dados reais). Ensaiado num clone com a **imagem dev da API** + CLI `laravel`: `cargo run` **não migra sozinho** (confirmado: `migrations` fica sem o `multiusuario` após subir; o auto-migrate é só no deploy k3s, via initContainer). No host não há cargo; roda tudo **dentro do container** (nome real no compose: **`finance-api`**):
  1. `pg_dump` **fresco** do `api_dev`: `podman exec finance-postgres pg_dump -U financas -d api_dev > ~/finance-backups/api_dev-$(date +%F-%H%M).sql` (há backups de 2026-12-28, mas tire um novo na hora).
  2. `podman-compose -f compose.dev.yaml up -d --build`.
  3. `podman exec finance-api laravel migrate --force` (aplica o `add_multiusuario`).
  4. `podman exec -it finance-api laravel usuario:criar <seu-email> --nome "<seu nome>"` — o **`-it` é obrigatório**: sem TTY o prompt de senha falha ("can't ask … without an interactive terminal"). Alternativa sem prompt: `--password '<senha>'` (fica no histórico do shell). E-mail é normalizado p/ minúsculas.
  5. `podman exec finance-api laravel dados:adotar <seu-email>` — **antes do primeiro login**. Se criar cartão/pessoa/conta logada antes de adotar, pode colidir no unique `(user_id, nome)` com os dados órfãos.

### A2 — esqueci-senha (Resend) ✅ (código + testes; só falta o segredo real no svr01)
- [x] `POST /api/esqueci-senha` + `POST /api/redefinir-senha` (fora do guard). Link montado com `send_reset_link_with` apontando para `FRONT_URL` (secção `Front` em `config/services.rs`, nunca o `Host`), `token`+`email` percent-encoded (encoder próprio, sem dep nova). `send_background` (sem worker de fila). Mailable `RedefinirSenhaEmail` em `src/mail.rs` (Message à mão, sem view). `impl From<&User> for Address` em `user.rs`. Resposta idêntica exista ou não o e-mail. Tokens no cache `database` (shared entre pods)
- [x] `pages/esqueci-senha.vue` + `pages/redefinir-senha.vue` (layout `cheio`, públicas no guard), link no `login.vue`, `esqueciSenha`/`redefinirSenha` no `useAuth` (envia `password_confirmation`); 422 distingue link inválido (`email`) × senha fraca/não confere (`password`)
- [x] Envs: `FRONT_URL` no `.env`/`.env.example` (dev `log`, `localhost:3000`); `MAIL_MAILER`/`MAIL_FROM_ADDRESS`/`RESEND_API_KEY` já existiam
- [x] Testes `tests/senha.rs` (6, verdes): fluxo troca a senha, token uso único, e-mail desconhecido = mesma resposta + nada enviado, link ignora `Host` forjado, confirmação divergente → 422, redefinir derruba sessões antigas. `guard_401` confirma que as duas rotas são públicas
- [ ] **Segredo real no `svr01`** (Secret `finance-secrets`: `RESEND_API_KEY`, `FRONT_URL`, `MAIL_MAILER=resend`, `MAIL_FROM_ADDRESS` em domínio verificado, `MAIL_FROM_NAME="Minhas Finanças"`) — follow-up fora deste repo. **QA/produção sobem SEM contas** (ninguém loga até rodar `usuario:criar` no cluster; + `dados:adotar` se os dados dela estiverem lá)
