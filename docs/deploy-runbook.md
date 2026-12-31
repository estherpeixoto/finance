# Runbook de deploy — Minhas Finanças (login / multiusuário / esqueci-senha)

_Atualizado em 2026-12-28._ Passo a passo para subir o app no estado atual (API Rust +
Postgres + front Nuxt, **com login e dados por usuário**). Para o contexto de infra mais
amplo (k3s, imagens, Traefik), ver `docs/deploy.md`; para o que ainda falta, `docs/o-que-falta.md`.

Há **dois cenários**:
- **A. Dev (compose)** — na máquina da Esther, com os dados em `api_dev`.
- **B. Produção (k3s / repo `svr01`)** — build no GitHub Actions, deploy no cluster.

> ⚠️ **A migração é forward-only.** Sempre faça `pg_dump` antes de migrar um banco com
> dados reais. Em dev, o `migrate` **não** roda sozinho; em produção, roda (initContainer).

---

## 0. Regras que valem nos dois cenários

- **Ninguém loga até existir uma conta.** Contas só nascem por comando
  (`usuario:criar`) — não há cadastro público.
- **`dados:adotar` antes do primeiro login.** Ele dá os registros órfãos (sem dono, vindos
  do corte do SQLite) ao usuário. Se você criar cartão/pessoa/conta **logada** antes de
  adotar, pode colidir no índice único `(user_id, nome)` com os órfãos.
- **`dados:adotar` é idempotente.** Rodar de novo adota só o que ainda estiver órfão
  (2ª vez = 0/0/0).
- O e-mail é normalizado para **minúsculas** em `usuario:criar`, `usuario:senha` e
  `dados:adotar` — e o login também. Use sempre o mesmo e-mail.

---

## A. Deploy em DEV (compose)

Container da API no compose: **`finance-api`** (imagem `minhas-financas-api-dev`, com a CLI
`laravel`). Postgres: `finance-postgres`, banco `api_dev`.

### A.1 Backup do `api_dev`
```bash
mkdir -p ~/finance-backups
podman exec finance-postgres pg_dump -U financas -d api_dev \
  > ~/finance-backups/api_dev-$(date +%F-%H%M).sql
```

### A.2 Subir o stack
```bash
podman-compose -f compose.dev.yaml up -d --build
```

### A.3 Migrar (manual — o `cargo run` do compose NÃO migra)
```bash
podman exec finance-api laravel migrate --force
```
Deve aplicar `2026_12_28_000001_add_multiusuario`. (Confirmado em ensaio: sem este passo o
banco fica sem a coluna `user_id`.)

### A.4 Criar a sua conta
Interativo (pede a senha — o **`-it` é obrigatório**, senão falha com _"can't ask … without
an interactive terminal"_):
```bash
podman exec -it finance-api laravel usuario:criar voce@exemplo.com --nome "Seu Nome"
```
Sem prompt (a senha fica no histórico do shell):
```bash
podman exec finance-api laravel usuario:criar voce@exemplo.com --nome "Seu Nome" --password 'suaSenhaForte'
```

### A.5 Adotar os dados existentes (ANTES do 1º login)
```bash
podman exec finance-api laravel dados:adotar voce@exemplo.com
# Esperado algo como: Adotados por ...: 5 cartão(ões), 6 pessoa(s), 4 conta(s) fixa(s).
```

### A.6 Verificar
- Abra http://localhost:3000 → deve cair em **/login**.
- Entre com o e-mail/senha → vê **só os seus** dados.
- Dê **F5** em `/pessoas` e num lançamento (SSR já carrega logado).
- **Sair** → acessar uma rota protegida cai em `/login` de novo.
- Trocar de senha pelo servidor: `podman exec -it finance-api laravel usuario:senha voce@exemplo.com`.

---

## B. Deploy em PRODUÇÃO (k3s / `svr01`)

O build/push das imagens e o deploy são do repo de infra **`svr01`** (GitHub Actions +
kustomize). Detalhes de cluster em `docs/deploy.md` e no `svr01`.

### B.1 Secret `finance-secrets` (no `svr01`)
Além da senha do Postgres (já existente), o **esqueci-senha** precisa de:

| Variável | Valor |
| --- | --- |
| `MAIL_MAILER` | `resend` |
| `RESEND_API_KEY` | a chave do Resend |
| `MAIL_FROM_ADDRESS` | remetente num **domínio verificado** no Resend |
| `MAIL_FROM_NAME` | `Minhas Finanças` (senão o e-mail sai como "Laravel") |
| `FRONT_URL` | `https://financas.ritualcore.com.br` (base do link de redefinição) |

> Enquanto ficar em `MAIL_MAILER=log`, os links de redefinição — **válidos** — são escritos
> no **log** do pod, não enviados. Os tokens de reset vivem no cache `database` (já
> in-cluster), então valem entre réplicas.

### B.2 Migração
O initContainer da API roda `api migrate --seed --force` **a cada deploy** (aplica o
`add_multiusuario` e semeia as 6 categorias; idempotente). **Não precisa migrar à mão.**

### B.3 Criar a conta e adotar (dentro do pod)
Produção sobe **sem nenhuma conta**. No pod da API (nome exato do namespace/deployment no
`svr01` — ajuste `<ns>`):
```bash
kubectl -n <ns> exec -it deploy/finance-api -- laravel usuario:criar voce@exemplo.com --nome "Seu Nome"
# Se os seus dados estiverem nesse banco de produção:
kubectl -n <ns> exec deploy/finance-api -- laravel dados:adotar voce@exemplo.com
```

### B.4 Verificar
- `https://financas.ritualcore.com.br` → cai em `/login`.
- Login → vê só os seus dados; F5 em páginas internas mantém logado.
- **Esqueci-senha:** pedir o link, conferir que chega o e-mail (ou, se em `log`, que o link
  aparece no log do pod apontando para `FRONT_URL`), redefinir e entrar com a senha nova.

---

## Rollback / cuidados

- A migração é **forward-only** (não há `down`). Para voltar, **restaure o `pg_dump`** de
  antes da migração num banco limpo.
- A coluna `user_id` entra **nullable + `CHECK (... NOT NULL) NOT VALID`**: as linhas
  antigas passam, mas todo INSERT novo sem dono é barrado (um insert esquecido não vira
  linha invisível). Depois de adotar, dá pra `VALIDATE` o check (ver `docs/o-que-falta.md`).
- `api/.env` **não** vai pro git (está no `.gitignore`); segredos de produção ficam no
  Secret do `svr01`, nunca no repo.

---

## Referências
- Infra/cluster (contexto amplo): `docs/deploy.md`
- Pendências e follow-ups: `docs/o-que-falta.md`
- Plano/decisões: `docs/plano.md` (Fase A), `docs/decisoes.md` (2026-12-28)
