# Subir em PRODUÇÃO — comandos prontos (primeira subida + login/esqueci-senha)

_Gerado em 2026-12-31._ Cutover do `finance` para o stack novo (API Rust + Postgres +
front Nuxt) em **produção**, já com **login/multiusuário** e **esqueci-senha (Resend)**.
Baseado em `svr01/docs/finance-deploy.md` (Parte 2) + os passos novos de auth.

> **Cenário:** primeira subida do stack novo em produção (o legado SQLite ainda serve
> `financas…`). Produção sobe **do zero** — sem dados; você reimporta os extratos pelo app.

## Onde rodar
Numa shell com **kubectl admin** no cluster (na VPS: `export KUBECONFIG=/etc/rancher/k3s/k3s.yaml`)
**e** um clone do **`svr01` na branch `main`, árvore limpa** (o `promote.sh` commita e dá push —
precisa de `kustomize` e push no `svr01`). O `git tag` do passo 1 é no repo **`finance`** (GitHub),
de onde você empurra.

## Pré-requisitos (confira antes)
- [ ] Código do finance validado em QA já está em `main`/`develop` do repo `finance`.
- [ ] Você tem **RESEND_API_KEY** e um **domínio verificado no Resend** (para o `MAIL_FROM_ADDRESS`).
- [ ] `svr01` clonado na VPS, branch `main`, `git pull --ff-only`, árvore limpa, com push.
- [ ] Namespaces `qa`/`production`, `ghcr-secret` e o ClusterIssuer já existem (bootstrap feito).

Defina a versão uma vez (ajuste — a anterior nos overlays é `v0.1.0`):
```sh
VER=v0.2.0
```

---

## 1. Criar a tag → CI builda as imagens `:$VER` (no repo `finance`)
```sh
# no clone do repo finance, no commit validado em QA (faça o merge p/ main se for seu fluxo):
git tag "$VER" && git push origin "$VER"
```
Acompanhe o workflow **build** no GitHub até publicar `ghcr.io/estherpeixoto/finance:$VER` e
`…/finance-api:$VER`. (Tag `v*` dispara o build; **não** dispara deploy — produção é só pelo
`promote.sh`.)

---

## 2. Secret `finance-secrets` no namespace `production`
Inclui a senha do Postgres, a `APP_KEY` **e** as chaves de e-mail (o Deployment injeta o Secret
inteiro via `envFrom`, então é só colocar aqui). A `RESEND_API_KEY` entra por `read -rs` pra não
ficar no histórico do shell.
```sh
read -rsp 'RESEND_API_KEY: ' RESEND_KEY; echo
PW=$(openssl rand -hex 24)   # -hex evita / e + que quebram a DATABASE_URL

kubectl create secret generic finance-secrets -n production \
  --from-literal=POSTGRES_PASSWORD="$PW" \
  --from-literal=DATABASE_URL="postgresql://financas:$PW@finance-postgres:5432/finance" \
  --from-literal=APP_KEY="base64:$(openssl rand -base64 32)" \
  --from-literal=MAIL_MAILER=resend \
  --from-literal=RESEND_API_KEY="$RESEND_KEY" \
  --from-literal=MAIL_FROM_ADDRESS='nao-responda@SEU-DOMINIO-VERIFICADO' \
  --from-literal=MAIL_FROM_NAME='Minhas Finanças' \
  --from-literal=FRONT_URL='https://financas.ritualcore.com.br'

unset RESEND_KEY PW
```
> Troque `SEU-DOMINIO-VERIFICADO` pelo domínio verificado no Resend (ex.:
> `nao-responda@ritualcore.com.br`). Se errar algo, apague e recrie:
> `kubectl delete secret finance-secrets -n production` e rode de novo.

---

## 3. Subir o Postgres de produção
```sh
kubectl apply -k apps/finance-postgres/overlays/production
kubectl -n production rollout status deployment/finance-postgres

# ICU presente? (o relatório por pessoa usa COLLATE "pt-BR-x-icu") — espere 1 linha:
kubectl -n production exec deploy/finance-postgres -- \
  psql -U financas -d finance -tAc "SELECT collname FROM pg_collation WHERE collname='pt-BR-x-icu';"
```
As tabelas **não** são criadas aqui — quem migra+semeia é o initContainer da API (passo 4).

---

## 4. Promover a API  (o initContainer roda `migrate --seed --force`)
```sh
./scripts/promote.sh finance-api production "$VER"
```
Confirme o `s` no prompt. Ao fim, o schema está criado, as 6 categorias semeadas e a migration
de multiusuário aplicada. Acompanhe se quiser:
```sh
kubectl -n production rollout status deployment/finance-api
kubectl -n production logs -l app=finance-api -c migrate --tail=30
```

---

## 5. Derrubar o legado (libera o host `financas…` e remove o PVC do SQLite)
```sh
kubectl delete -k apps/finance/overlays/production
# erro final "configmaps app-config-… not found" é inofensivo; limpe a sobra:
kubectl -n production delete cm -l app.kubernetes.io/name=finance
```

---

## 6. Promover o front (assume `financas…`)
```sh
./scripts/promote.sh finance-front production "$VER"
kubectl -n production rollout status deployment/finance-front
```

---

## 7. Criar o primeiro usuário admin (produção sobe SEM contas)
Login agora é obrigatório; nenhuma conta existe ainda. O entrypoint da imagem é `api`, então o
comando de console é `api usuario:criar`. O `-it` é necessário para o prompt de senha:
```sh
kubectl -n production exec -it deploy/finance-api -- \
  api usuario:criar voce@exemplo.com --nome "Seu Nome" --admin
```
> Digite a senha quando pedir. No **primeiro login** o app pode exigir que você **defina uma
> nova senha** (senha provisória). Para promover/criar outros usuários depois: pela tela
> `/usuarios` (admin) ou `api usuario:admin <email>` / `api usuario:criar <email> --nome "…"`.

---

## 8. Validar
Abra **https://financas.ritualcore.com.br**:
- [ ] Cai em `/login`; entrar com o admin → (se pedir) trocar a senha → ver o app vazio.
- [ ] **Esqueci-senha:** peça o link, confira que o e-mail **chega de verdade** (Resend),
      que o link aponta para `https://financas.ritualcore.com.br/redefinir-senha?...`,
      redefina e entre com a senha nova.
- [ ] Criar um cartão e importar um extrato (produção começa sem dados).

Checagem rápida por CLI:
```sh
kubectl -n production get pods -o wide
curl -sS -o /dev/null -w '%{http_code}\n' https://financas.ritualcore.com.br/api/version   # 200
```

---

## Se der errado
```sh
kubectl -n production get pods -o wide
kubectl -n production logs -l app=finance-api --all-containers --tail=50
```
- **API em `CreateContainerConfigError`** → faltou/erro no Secret (passo 2).
- **initContainer `migrate` em retry** → Postgres não subiu (passo 3 antes do 4), `DATABASE_URL`
  com host errado (tem que ser `finance-postgres:5432`), ou senha não bate com `POSTGRES_PASSWORD`.
- **Esqueci-senha não envia** → `MAIL_MAILER` tem que ser `resend` e `MAIL_FROM_ADDRESS` num
  domínio verificado; confira no log da API. Para só ligar o e-mail depois (sem recriar o Secret):
  ```sh
  kubectl -n production patch secret finance-secrets --type merge \
    -p "{\"stringData\":{\"MAIL_MAILER\":\"resend\",\"RESEND_API_KEY\":\"re_xxx\"}}"
  kubectl -n production rollout restart deployment/finance-api
  ```
- **Rollback** → promova a tag anterior: `./scripts/promote.sh <app> production <vX.Y.Z>`.
  (O schema é forward-only; a migration de multiusuário é idempotente num banco já migrado.)

## Backup
O `finance-postgres` já sobe com um CronJob diário (`pg_dump -Fc` às 03:00, retém 14 dias) no PVC
`finance-postgres-backup`. Para tirar do nó, copie esse volume pra fora, fora do k8s.

---
_Referências: `svr01/docs/finance-deploy.md` (runbook oficial), `finance/docs/deploy-runbook.md`
(dev + visão geral), `finance/docs/o-que-falta.md`._
