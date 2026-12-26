// Funções puras de data do domínio.
//
// Regra: datas são "sem hora" (`YYYY-MM-DD`) e avaliadas no fuso America/Sao_Paulo.
// Por isso trabalhamos com strings `YYYY-MM-DD` e inteiros — a comparação
// lexicográfica de `YYYY-MM-DD` já é cronológica — e evitamos `new Date('YYYY-MM-DD')`,
// que seria interpretado em UTC e abriria espaço para erro de fuso.

/** Último dia do mês (1–12), tratando bissexto automaticamente. */
export function ultimoDiaDoMes(ano: number, mes: number): number {
  // `new Date(ano, mes, 0)` = dia 0 do mês seguinte = último dia de `mes`.
  // Construção em horário local, sem parsing de string → sem risco de fuso.
  return new Date(ano, mes, 0).getDate()
}

function pad2(n: number): string {
  return String(n).padStart(2, '0')
}

function montarData(ano: number, mes: number, dia: number): string {
  return `${ano}-${pad2(mes)}-${pad2(dia)}`
}

/**
 * Próxima data `YYYY-MM-DD` cujo dia do mês é `dia`.
 * Se o mês não tem esse dia (ex.: 31 em fevereiro), usa o último dia do mês.
 * `inclusive` (padrão true): aceita a própria `aPartirDe`; senão, exige data estritamente maior.
 */
export function proximaOcorrenciaDoDia(
  dia: number,
  aPartirDe: string,
  { inclusive = true }: { inclusive?: boolean } = {},
): string {
  const [ano, mes] = aPartirDe.split('-').map(Number) as [number, number, number]

  // Candidata no mês de `aPartirDe`.
  const candidataMesAtual = montarData(ano, mes, Math.min(dia, ultimoDiaDoMes(ano, mes)))
  const serve = inclusive ? candidataMesAtual >= aPartirDe : candidataMesAtual > aPartirDe
  if (serve) return candidataMesAtual

  // Senão, mês seguinte (com virada de ano).
  const proxAno = mes === 12 ? ano + 1 : ano
  const proxMes = mes === 12 ? 1 : mes + 1
  return montarData(proxAno, proxMes, Math.min(dia, ultimoDiaDoMes(proxAno, proxMes)))
}

/** Mês seguinte de um `YYYY-MM` (vira o ano em dezembro). `"2026-12"` → `"2027-01"`. */
export function mesSeguinte(mesRef: string): string {
  const [ano, mes] = mesRef.split('-').map(Number) as [number, number]
  return mes === 12 ? `${ano + 1}-01` : `${ano}-${pad2(mes + 1)}`
}

/** Data de hoje (`YYYY-MM-DD`) no fuso America/Sao_Paulo. */
export function hojeEmSaoPaulo(): string {
  // en-CA formata como `YYYY-MM-DD`.
  return new Intl.DateTimeFormat('en-CA', {
    timeZone: 'America/Sao_Paulo',
  }).format(new Date())
}
