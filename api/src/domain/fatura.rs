//! Regras de fatura (espelha `server/utils/fatura.ts`, docs/modelo-dados.md).
//!
//! `status_fatura` é pura. As demais leem/criam no banco com `db::query!`; quando
//! chamadas dentro de `db::transaction`, participam da transação automaticamente.
//!
//! Nota: no `db::query!`, todo `{x}` é um parâmetro vinculado (nunca injeção de SQL),
//! então listas de colunas e trechos condicionais são escritos literalmente, e o
//! filtro de arquivadas usa um parâmetro booleano.

use laravel::db;
use serde::Serialize;

use super::datas::{proxima_ocorrencia_do_dia, ultimo_dia_do_mes};
use super::registros::{Cartao, Fatura};

/// Status derivado (nunca gravado). Comparação lexicográfica de `YYYY-MM-DD` = cronológica.
pub fn status_fatura(paga_em: &Option<String>, data_fechamento: &str, hoje: &str) -> &'static str {
    if paga_em.is_some() {
        "paga"
    } else if data_fechamento >= hoje {
        "aberta"
    } else {
        "fechada"
    }
}

/// Datas de uma fatura calculadas a partir do cartão e de uma referência.
fn datas_da_fatura(
    cartao: &Cartao,
    base_fechamento: &str,
    inclusive_fechamento: bool,
) -> (String, String, String) {
    let data_fechamento =
        proxima_ocorrencia_do_dia(cartao.dia_fechamento, base_fechamento, inclusive_fechamento);
    let data_vencimento =
        proxima_ocorrencia_do_dia(cartao.dia_vencimento, &data_fechamento, false);
    let mes_referencia = data_vencimento[0..7].to_string();
    (data_fechamento, data_vencimento, mes_referencia)
}

async fn obter_cartao(cartao_id: i64) -> laravel::Result<Cartao> {
    db::query!(
        "SELECT id, nome, cor, limite_centavos, dia_fechamento, dia_vencimento, criado_em \
         FROM cartao WHERE id = {cartao_id}"
    )
    .select_one_as::<Cartao>()
    .await?
    .ok_or_else(|| laravel::Error::msg(format!("Cartão {cartao_id} não encontrado")))
}

/// Insere a fatura; se já existir (índice único cartão+mês), devolve a existente.
async fn criar_ou_obter_fatura(
    cartao_id: i64,
    mes_referencia: &str,
    data_fechamento: &str,
    data_vencimento: &str,
) -> laravel::Result<Fatura> {
    let inserida = db::query!(
        "INSERT INTO fatura (cartao_id, mes_referencia, data_fechamento, data_vencimento) \
         VALUES ({cartao_id}, {mes_referencia}, {data_fechamento}, {data_vencimento}) \
         ON CONFLICT DO NOTHING \
         RETURNING id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em"
    )
    .insert_returning_as::<Fatura>()
    .await?;
    if let Some(fatura) = inserida {
        return Ok(fatura);
    }

    db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE cartao_id = {cartao_id} AND mes_referencia = {mes_referencia}"
    )
    .select_one_as::<Fatura>()
    .await?
    .ok_or_else(|| laravel::Error::msg("fatura não encontrada após conflito"))
}

/// Fatura aberta do cartão: a de menor `data_fechamento >= hoje`. Cria se não existir.
pub async fn fatura_aberta(cartao_id: i64, hoje: &str) -> laravel::Result<Fatura> {
    let existente = db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE cartao_id = {cartao_id} AND data_fechamento >= {hoje} \
         ORDER BY data_fechamento ASC LIMIT 1"
    )
    .select_one_as::<Fatura>()
    .await?;
    if let Some(fatura) = existente {
        return Ok(fatura);
    }

    let cartao = obter_cartao(cartao_id).await?;
    let (data_fechamento, data_vencimento, mes_referencia) = datas_da_fatura(&cartao, hoje, true);
    criar_ou_obter_fatura(cartao_id, &mes_referencia, &data_fechamento, &data_vencimento).await
}

/// A fatura do mesmo cartão com o `mes_referencia` seguinte; cria se não existir.
pub async fn proxima_fatura(fatura: &Fatura) -> laravel::Result<Fatura> {
    let cartao = obter_cartao(fatura.cartao_id).await?;
    let (data_fechamento, data_vencimento, mes_referencia) =
        datas_da_fatura(&cartao, &fatura.data_fechamento, false);
    criar_ou_obter_fatura(fatura.cartao_id, &mes_referencia, &data_fechamento, &data_vencimento)
        .await
}

/// Fatura do cartão para um vencimento `YYYY-MM-DD` (usada na importação por CSV).
pub async fn obter_fatura_do_vencimento(
    cartao_id: i64,
    vencimento: &str,
) -> laravel::Result<Fatura> {
    let mes_referencia = vencimento[0..7].to_string();
    let existente = db::query!(
        "SELECT id, cartao_id, mes_referencia, data_fechamento, data_vencimento, paga_em \
         FROM fatura WHERE cartao_id = {cartao_id} AND mes_referencia = {mes_referencia}"
    )
    .select_one_as::<Fatura>()
    .await?;
    if let Some(fatura) = existente {
        return Ok(fatura);
    }

    let cartao = obter_cartao(cartao_id).await?;
    let ano: i64 = vencimento[0..4].parse().expect("ano YYYY");
    let mes: i64 = vencimento[5..7].parse().expect("mês MM");
    let dia_venc: i64 = vencimento[8..10].parse().expect("dia DD");
    let (mut fech_ano, mut fech_mes) = (ano, mes);
    if cartao.dia_fechamento > dia_venc {
        fech_mes = if mes == 1 { 12 } else { mes - 1 };
        fech_ano = if mes == 1 { ano - 1 } else { ano };
    }
    let fech_dia = cartao.dia_fechamento.min(ultimo_dia_do_mes(fech_ano, fech_mes));
    let data_fechamento = format!("{fech_ano:04}-{fech_mes:02}-{fech_dia:02}");

    criar_ou_obter_fatura(cartao_id, &mes_referencia, &data_fechamento, vencimento).await
}

/// Total da fatura: soma das parcelas de compras **ativas** (0 se vazia).
pub async fn total_fatura(fatura_id: i64) -> laravel::Result<i64> {
    Ok(db::query!(
        "SELECT coalesce(sum(p.valor_centavos), 0)::bigint FROM parcela p \
         INNER JOIN compra c ON c.id = p.compra_id \
         WHERE p.fatura_id = {fatura_id} AND c.arquivada_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0))
}

#[derive(Debug, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LancamentoDaFatura {
    pub parcela_id: i64,
    pub compra_id: i64,
    pub descricao: String,
    pub titulo_original: Option<String>,
    pub categoria: String,
    pub numero: i64,
    pub num_parcelas: i64,
    pub valor_centavos: i64,
    pub dividido_centavos: i64,
    pub a_receber_centavos: i64,
}

/// Lançamentos de uma fatura: cada parcela em join com a compra e a categoria.
/// `arquivados: true` devolve só as arquivadas (seção "Arquivados").
pub async fn lancamentos_da_fatura(
    fatura_id: i64,
    arquivados: bool,
) -> laravel::Result<Vec<LancamentoDaFatura>> {
    db::query!(
        "SELECT p.id AS parcela_id, c.id AS compra_id, c.descricao, c.titulo_original, \
                cat.nome AS categoria, p.numero, c.num_parcelas, p.valor_centavos, \
                coalesce((SELECT sum(d.valor_centavos) FROM divisao d \
                    WHERE d.parcela_id = p.id), 0)::bigint AS dividido_centavos, \
                coalesce((SELECT sum(d.valor_centavos) FROM divisao d \
                    WHERE d.parcela_id = p.id AND d.recebido_em IS NULL), 0)::bigint \
                    AS a_receber_centavos \
         FROM parcela p \
         INNER JOIN compra c ON c.id = p.compra_id \
         INNER JOIN categoria cat ON cat.id = c.categoria_id \
         WHERE p.fatura_id = {fatura_id} AND (c.arquivada_em IS NOT NULL) = {arquivados}::boolean \
         ORDER BY c.id ASC, p.numero ASC"
    )
    .select_as::<LancamentoDaFatura>()
    .await
}

/// Limite disponível: `limite_centavos` menos as parcelas em faturas **não pagas**.
pub async fn limite_disponivel(cartao_id: i64) -> laravel::Result<i64> {
    let limite = db::query!("SELECT limite_centavos FROM cartao WHERE id = {cartao_id}")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("Cartão {cartao_id} não encontrado")))?;

    let comprometido = db::query!(
        "SELECT coalesce(sum(p.valor_centavos), 0)::bigint FROM parcela p \
         INNER JOIN fatura f ON f.id = p.fatura_id \
         INNER JOIN compra c ON c.id = p.compra_id \
         WHERE f.cartao_id = {cartao_id} AND f.paga_em IS NULL AND c.arquivada_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(limite - comprometido)
}

#[derive(Debug, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LancamentoRecente {
    pub compra_id: i64,
    pub descricao: String,
    pub categoria: String,
    pub num_parcelas: i64,
    pub valor_total_centavos: i64,
}

/// Últimas compras do cartão (por id desc), com a categoria.
pub async fn ultimos_lancamentos(
    cartao_id: i64,
    limite: i64,
) -> laravel::Result<Vec<LancamentoRecente>> {
    db::query!(
        "SELECT c.id AS compra_id, c.descricao, cat.nome AS categoria, \
                c.num_parcelas, c.valor_total_centavos \
         FROM compra c \
         INNER JOIN categoria cat ON cat.id = c.categoria_id \
         WHERE c.cartao_id = {cartao_id} AND c.arquivada_em IS NULL \
         ORDER BY c.id DESC LIMIT {limite}"
    )
    .select_as::<LancamentoRecente>()
    .await
}
