# O que falta — login / multiusuário / esqueci-senha (Fase A)

_Atualizado em 2026-12-28._

A **Fase A** (login/logout + multiusuário com dados por usuário + esqueci-senha via
Resend) está **implementada, testada e validada no stack** — ver `docs/plano.md` (Fase A)
e `docs/decisoes.md` (2026-12-28). Este arquivo lista só o que **ainda falta**, separado
entre o que é obrigatório pra ir ao ar e o que é opcional.

Como foi validado: `cargo test` (30 suítes / 128 testes verdes), `eslint` limpo,
`nuxt build` ok, e um ensaio ponta-a-ponta em containers one-off contra um **clone** do
`api_dev` (o `api_dev` nunca foi tocado) — login A/B, isolamento (inclusive **40
requisições SSR concorrentes A+B sem nenhum vazamento**), logout→401, e o fluxo de
esqueci→redefinir→login.

---

## 1. Obrigatório para ir ao ar

### 1.1 Commit (nada está commitado)
Tudo está na branch `feat/auth-multiusuario`, **sem nada em staging**. Arquivos novos e
modificados (incluindo o root `CLAUDE.md`). O `api/.env` está no `.gitignore` (conferido)
— **não** commitar segredos. Ver a lista com `git status`.

### 1.2 Migrar os dados reais (passo manual seu)
O deploy e a migração estão detalhados em **`docs/deploy-runbook.md`**. Resumo:
- **Dev (compose):** o `cargo run` **não** migra sozinho — rodar `laravel migrate --force`
  dentro do container `finance-api`, depois `usuario:criar` e `dados:adotar`
  (**antes do primeiro login**). Fazer `pg_dump` do `api_dev` antes.
- **Produção (k3s):** o `migrate` roda sozinho (initContainer), mas **a conta não** —
  rodar `usuario:criar` (e `dados:adotar` se os dados estiverem lá) dentro do pod.

### 1.3 Segredo no `svr01` (produção)
No Secret `finance-secrets` do repo de infra `svr01`:
`MAIL_MAILER=resend`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS` (domínio verificado no Resend),
`MAIL_FROM_NAME="Minhas Finanças"`, `FRONT_URL=https://financas.ritualcore.com.br`.
Enquanto ficar no `MAIL_MAILER=log`, os links de redefinição — válidos — vão **pro log**,
não pro e-mail.

---

## 2. Não testado (vale conferir antes/depois de subir)

- **Clique real no navegador.** A validação foi por `curl`, não por UI. Ainda não foram
  exercitados num navegador: o formulário de login, o botão **Sair**, o redirect
  automático ao expirar a sessão (401) e a tela de **redefinir senha**.
- **E-mail real pelo Resend.** Nenhum e-mail passou de fato pelo provedor — só pelo mailer
  `log` (o link sai correto, apontando pro `FRONT_URL`). Testar um envio real após o 1.3.
- **`nuxt typecheck`.** Não roda sem instalar `vue-tsc` (dependência nova — não adicionei
  sem perguntar). `eslint` e `nuxt build` passam; o typecheck estrito fica pendente.

---

## 3. Decisões suas (opcionais)

- **"Lembrar de mim".** O front não envia `remember`, então a sessão cai após **120 min
  ocioso** (inclusive no celular). Se quiser manter logado por mais tempo, dá pra adicionar
  um checkbox "lembrar de mim" no login (o backend já aceita `remember` no `POST /login`).
- **Sem CI de Rust no GitHub.** O `api/.github/workflows/ci.yml` **não está na raiz do
  repo**, então o GitHub o ignora — só o `build.yml` (raiz) roda, e ele só builda/pusha as
  imagens. Ou seja: `clippy`, `cargo fmt --check` e `cargo test` **não rodam no PR**. A
  formatação do Rust está **não verificada** (não rodei `cargo fmt`: o rustfmt do container
  de dev diverge do stable e reformataria o repo todo). Opções: mover o `ci.yml` pra
  `.github/workflows/` da raiz, ou adicionar os checks ao `build.yml`.

---

## 4. Endurecimento (depois, sem pressa)

- **`VALIDATE` do CHECK `user_id`.** As 3 raízes (`cartao`, `pessoa`, `conta_fixa`) têm
  `CHECK (user_id IS NOT NULL) NOT VALID`. Depois de adotar os dados (zero linhas órfãs),
  dá pra rodar `VALIDATE CONSTRAINT` em cada uma pra endurecer (as linhas atuais já
  passam; o `NOT VALID` só adia a checagem das antigas).
- **Throttle por IP real.** O throttle do login/`esqueci-senha` usa o IP do proxy (todos
  caem no mesmo balde). A chave por e-mail já limita o essencial; se quiser IP real,
  configurar `trust_proxies` + repassar `X-Forwarded-For`. _Risco conhecido:_ sem isso,
  quem souber um e-mail cadastrado consegue travar o login daquele e-mail pelo throttle.

---

## Referências
- Plano e checkboxes: `docs/plano.md` (Fase A)
- Runbook de deploy: `docs/deploy-runbook.md`
- Decisões: `docs/decisoes.md` (2026-12-28)
- Modelo de dados / regras de posse: `docs/modelo-dados.md` (seção "Multiusuário")
