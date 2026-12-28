# Tracking — subir o finance no k3s (fases K*)

**O que é:** o checklist de status do deploy — o que está pronto e o que falta.
**O que não é:** o passo a passo. Os comandos vivem no repo **svr01**: runbook em
`docs/finance-deploy.md`, manifests em `apps/finance-api/`, `apps/finance-front/` e
`apps/finance-postgres/`.

Legenda: 🤖 = feito pelo Claude (código/manifests/validação local) · 👤 = você (VPS/cluster/push).

Arquitetura: 3 apps **dentro do cluster**, uma instância por namespace — `finance-front`,
`finance-api` (Rust) e `finance-postgres` (Postgres com PVC + backup diário). O Postgres deixou
de ser no host da VPS: agora é um app do cluster, gerenciado pelo mesmo `kubectl`/kustomize.

---

## Pronto 🤖

- [x] **K0–K1** — imagens de produção (front + API Rust), CI (`build.yml`), validação da imagem
      release (migra+semeia, fuso, TrustHosts). Commits `1391bbc`, `3efc6e8`.
- [x] **K2** — imagens non-root, manifests dos apps no `svr01` (Deployment/Service/Ingress,
      initContainer, overlays `qa`/`production`), lab no kind. Commit `a4beec1`.
- [x] Código + CI do finance já em **`origin/develop`** e **`origin/main`** (PR #4).
- [x] **Postgres in-cluster** — app `finance-postgres` (Deployment + PVC + Service + CronJob de
      backup), validado local (ICU pt-BR, `pg_dump`/`pg_restore`). Substitui o Postgres no host.
- [x] VPS: k3s + bootstrap prontos. O legado (SQLite) ainda ocupa `financas…`, mas **sem dados
      reais** — pode ser derrubado sem backup.

## Falta 👤

Ordem e comandos exatos no runbook `svr01/docs/finance-deploy.md`.

- [ ] **Merge dos manifests do `svr01` para `main`** — o `deploy-qa.yml` dá checkout em `main`;
      sem isso o deploy de QA quebra.
- [ ] **K3 — QA:** Secret `finance-secrets` no ns `qa` (kubeconfig **admin**; o `KUBECONFIG_QA`
      não cria secrets) → subir o `finance-postgres` → tirar o legado do `qa` → disparar o deploy
      (push na `develop`) → validar `https://qa.financas.ritualcore.com.br`.
- [ ] **K4 — produção:** Secret no ns `production` → subir o `finance-postgres` → criar a tag
      `vX.Y.Z` (push → build) → `promote.sh finance-api` → derrubar o legado de produção →
      `promote.sh finance-front` → reimportar extratos → validar `https://financas.ritualcore.com.br`.
- [ ] **Limpeza:** remover `apps/finance/` (legado) do `svr01` após o corte confirmado.
