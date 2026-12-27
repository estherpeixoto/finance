# Tracking — subir o finance no k3s (fases K*)

Checklist vivo do deploy. Marque `[x]` ao concluir. Legenda de responsável:
🤖 = feito pelo Claude (código/manifests/validação local) · 👤 = você (VPS/cluster/push).

Detalhes: plano em [plano.md](plano.md) · decisões em [decisoes.md](decisoes.md) ·
runbook e manifests no repo **svr01**: `docs/finance-deploy.md`,
`cluster/provision/postgres-host.md`, `apps/finance-api/`, `apps/finance-front/`.

Arquitetura: 2 imagens (`finance` = front, `finance-api` = Rust) · 2 apps no cluster
(stateless) · Postgres **fora** do cluster, no host da VPS (`finance_qa`/`finance_prod`).

---

## K0 — repo finance: imagens + CI ✅ 🤖 (commit `1391bbc`)
- [x] `api/Containerfile` de produção (multi-stage release, non-root)
- [x] `.dockerignore`/`.containerignore` excluindo `api/` do build do front
- [x] `build.yml`: duas imagens (front + api) + `deploy-qa` disparado por app
- [x] Branches `develop` e `main`; README reescrito

## K1 — validar a imagem em produção, local ✅ 🤖 (commit `3efc6e8`)
- [x] Imagem release serve em `APP_ENV=production`: `/up`, 404 JSON, escrita, import + reimport idempotente, leituras analíticas sobre dados reais
- [x] TrustHosts: `middleware.trust_hosts(["*"])` (API interna, sem ingress)
- [x] initContainer = `api migrate --seed --force` (idempotente; 6 categorias)
- [x] Fuso `America/Sao_Paulo` resolve na imagem slim (tzdata presente)

## K2 — imagens non-root + manifests + ensaio no kind 🔶 (quase tudo 🤖)
- [x] 🤖 `api/Containerfile` non-root (uid 1000) — validado
- [x] 🤖 `Containerfile` do front non-root (user `node`)
- [x] 🤖 Front↔API↔Postgres ponta a ponta em imagens de produção (GET/POST/SSR/proxy)
- [x] 🤖 svr01 `apps/finance-api/` (Deployment+Service ClusterIP, initContainer, sem ingress)
- [x] 🤖 svr01 `apps/finance-front/` (Deployment+Service+Ingress+redirect; `API_PROXY_TARGET`; probe TCP)
- [x] 🤖 Overlays `qa`/`production` dos dois apps (kustomize build OK)
- [x] 🤖 Lab `local/` estendido pros dois apps (`lib.sh`, `deploy-qa.sh`)
- [x] 🤖 Ensaio kind — `finance-api`: rollout ok, initContainer migrou+semeou, Postgres externo alcançado, Service DNS `/up`=200
- [ ] 🤖 Ensaio kind — `finance-front`: rollout + proxy pelo Traefik
- [ ] 👤 VPS: Postgres `17-alpine` no host (quadlet) + `pg_hba` 10.42.0.0/16 + ufw + `finance_qa`/`finance_prod` com ICU → `cluster/provision/postgres-host.md`

## K3 — deploy automático em QA ⬜ (👤)
- [ ] 👤 Criar Secret `finance-api-secrets` no ns `qa` (`APP_KEY` + `DATABASE_URL`→`finance_qa`)
- [ ] 👤 Tirar o monólito legado do `qa` (ocupa `qa.financas…`): `kubectl delete -k apps/finance/overlays/qa`
- [ ] 👤 Push na `develop` → 2 imagens → `deploy-qa` dos 2 apps
- [ ] 👤 Validar `https://qa.financas.ritualcore.com.br` (TLS, criar cartão, importar extrato)

## K4 — produção ⬜ (👤)
- [ ] 👤 Criar Secret `finance-api-secrets` no ns `production` (→ `finance_prod`)
- [ ] 👤 `promote.sh finance-api production vX.Y.Z`
- [ ] 👤 Aposentar legado: `kubectl delete -k apps/finance/overlays/production` **antes** de promover o front
- [ ] 👤 `promote.sh finance-front production vX.Y.Z` (assume `financas…`)
- [ ] 👤 Dados do zero: seed (initContainer) + reimportar extratos pelo app
- [ ] 👤 `pg_dump` cron no host (os dois bancos) → `postgres-host.md`
- [ ] 🤖 Limpeza: remover `apps/finance/` do svr01 após o corte confirmado

---

## Handoff — o que depende de você

1. **Postgres no host** (K2) — runbook pronto em `svr01/cluster/provision/postgres-host.md`.
2. **Secrets** (K3/K4) — comandos em `svr01/docs/finance-deploy.md` (eu não crio: o RBAC de qa não cria secrets).
3. **Push** — nada foi empurrado. As branches `develop`/`main` do finance e os commits do svr01 estão **locais**, esperando seu OK. O push de `develop` dispara o deploy em QA, então só depois do Postgres de QA existir.
