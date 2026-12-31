//! Divisão de despesas (espelha `server/utils/divisao.ts`).
//!
//! Uma divisão é o que uma pessoa deve numa linha da fatura (parcela): um "a receber"
//! que não altera o total nem o limite. A sua parte é o resto (valor − soma das divisões).
//! Nas checagens soma≤valor, a parcela é travada com `FOR UPDATE` dentro da transação
//! (o SQLite síncrono serializava isso; no Postgres com pool é preciso o lock).

use laravel::db;
use serde::Serialize;

use super::datas::hoje_em_sao_paulo;
use super::rateio::ratear;
use super::registros::{Divisao, Parcela, Pessoa};

async fn carregar_parcela(parcela_id: i64) -> laravel::Result<Parcela> {
    db::query!(
        "SELECT id, compra_id, fatura_id, numero, valor_centavos FROM parcela WHERE id = {parcela_id}"
    )
    .select_one_as::<Parcela>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Parcela {parcela_id} não encontrada")))
}

/// Trava a parcela (FOR UPDATE) para serializar as checagens de soma concorrentes.
async fn travar_parcela(parcela_id: i64) -> laravel::Result<Parcela> {
    db::query!(
        "SELECT id, compra_id, fatura_id, numero, valor_centavos FROM parcela \
         WHERE id = {parcela_id} FOR UPDATE"
    )
    .select_one_as::<Parcela>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Parcela {parcela_id} não encontrada")))
}

/// Soma das divisões de uma parcela, opcionalmente ignorando uma divisão (ao editar).
async fn soma_divisoes(parcela_id: i64, exceto: Option<i64>) -> laravel::Result<i64> {
    let total = match exceto {
        Some(ex) => {
            db::query!(
                "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao \
                 WHERE parcela_id = {parcela_id} AND id <> {ex}"
            )
            .scalar::<i64>()
            .await?
        }
        None => {
            db::query!(
                "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao \
                 WHERE parcela_id = {parcela_id}"
            )
            .scalar::<i64>()
            .await?
        }
    };
    Ok(total.unwrap_or(0))
}

/// Pessoa do usuário por id, ou cria/obtém por nome (find-or-create idempotente, por dono).
pub async fn resolver_pessoa(
    usuario_id: i64,
    pessoa_id: Option<i64>,
    nome: Option<&str>,
) -> laravel::Result<Pessoa> {
    if let Some(pid) = pessoa_id {
        return db::query!(
            "SELECT id, nome, criado_em FROM pessoa WHERE id = {pid} AND user_id = {usuario_id}"
        )
        .select_one_as::<Pessoa>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, format!("Pessoa {pid} não encontrada")));
    }

    let limpo = nome.unwrap_or("").trim();
    if limpo.is_empty() {
        return Err(laravel::abort_with(400, "Informe a pessoa"));
    }
    if let Some(p) = db::query!(
        "SELECT id, nome, criado_em FROM pessoa WHERE nome = {limpo} AND user_id = {usuario_id}"
    )
    .select_one_as::<Pessoa>()
    .await?
    {
        return Ok(p);
    }
    let inserida = db::query!(
        "INSERT INTO pessoa (user_id, nome) VALUES ({usuario_id}, {limpo}) \
         ON CONFLICT (user_id, nome) DO NOTHING RETURNING id, nome, criado_em"
    )
    .insert_returning_as::<Pessoa>()
    .await?;
    if let Some(p) = inserida {
        return Ok(p);
    }
    db::query!(
        "SELECT id, nome, criado_em FROM pessoa WHERE nome = {limpo} AND user_id = {usuario_id}"
    )
    .select_one_as::<Pessoa>()
    .await?
    .ok_or_else(|| laravel::Error::msg("pessoa não encontrada após conflito"))
}

#[derive(Debug, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DivisaoDaParcela {
    pub id: i64,
    pub pessoa_id: i64,
    pub pessoa: String,
    pub valor_centavos: i64,
    pub recebido_em: Option<String>,
    pub status: String,
}

/// Divisões de uma parcela, com o nome da pessoa e o status derivado.
pub async fn divisoes_da_parcela(parcela_id: i64) -> laravel::Result<Vec<DivisaoDaParcela>> {
    db::query!(
        "SELECT d.id, d.pessoa_id, p.nome AS pessoa, d.valor_centavos, d.recebido_em, \
                CASE WHEN d.recebido_em IS NULL THEN 'em aberto' ELSE 'recebido' END AS status \
         FROM divisao d INNER JOIN pessoa p ON p.id = d.pessoa_id \
         WHERE d.parcela_id = {parcela_id} ORDER BY d.id ASC"
    )
    .select_as::<DivisaoDaParcela>()
    .await
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumoDivisao {
    pub valor_parcela_centavos: i64,
    pub dividido_centavos: i64,
    pub a_receber_centavos: i64,
    pub sua_parte_centavos: i64,
}

/// Resumo de uma parcela: valor, dividido, a receber e a sua parte (resto).
pub async fn resumo_divisao_parcela(parcela_id: i64) -> laravel::Result<ResumoDivisao> {
    let parcela = carregar_parcela(parcela_id).await?;
    let dividido = soma_divisoes(parcela_id, None).await?;
    let a_receber = db::query!(
        "SELECT coalesce(sum(valor_centavos), 0)::bigint FROM divisao \
         WHERE parcela_id = {parcela_id} AND recebido_em IS NULL"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    Ok(ResumoDivisao {
        valor_parcela_centavos: parcela.valor_centavos,
        dividido_centavos: dividido,
        a_receber_centavos: a_receber,
        sua_parte_centavos: parcela.valor_centavos - dividido,
    })
}

/// Cria uma divisão; valida que a soma não ultrapassa o valor da parcela.
pub async fn criar_divisao(
    usuario_id: i64,
    parcela_id: i64,
    pessoa_id: Option<i64>,
    nome: Option<&str>,
    valor_centavos: i64,
) -> laravel::Result<Divisao> {
    db::transaction(async |_tx| {
        let parcela = travar_parcela(parcela_id).await?;
        let pessoa = resolver_pessoa(usuario_id, pessoa_id, nome).await?;

        let ja_existe =
            db::query!("SELECT id FROM divisao WHERE parcela_id = {parcela_id} AND pessoa_id = {pessoa.id}")
                .scalar::<i64>()
                .await?
                .is_some();
        if ja_existe {
            return Err(laravel::abort_with(
                400,
                "Essa pessoa já está nesta divisão — edite o valor existente",
            ));
        }

        let novo_total = soma_divisoes(parcela_id, None).await? + valor_centavos;
        if novo_total > parcela.valor_centavos {
            return Err(laravel::abort_with(400, "A soma das divisões ultrapassa o valor da parcela"));
        }

        db::query!(
            "INSERT INTO divisao (parcela_id, pessoa_id, valor_centavos) \
             VALUES ({parcela_id}, {pessoa.id}, {valor_centavos}) \
             RETURNING id, parcela_id, pessoa_id, valor_centavos, recebido_em, criado_em"
        )
        .insert_returning_as::<Divisao>()
        .await?
        .ok_or_else(|| laravel::Error::msg("insert de divisão não retornou linha"))
    })
    .await
}

/// Atualiza o valor de uma divisão; revalida a soma.
pub async fn atualizar_divisao(id: i64, valor_centavos: i64) -> laravel::Result<Divisao> {
    db::transaction(async |_tx| {
        let atual = db::query!(
            "SELECT id, parcela_id, pessoa_id, valor_centavos, recebido_em, criado_em \
             FROM divisao WHERE id = {id}"
        )
        .select_one_as::<Divisao>()
        .await?
        .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))?;

        let parcela = travar_parcela(atual.parcela_id).await?;
        let novo_total = soma_divisoes(atual.parcela_id, Some(id)).await? + valor_centavos;
        if novo_total > parcela.valor_centavos {
            return Err(laravel::abort_with(400, "A soma das divisões ultrapassa o valor da parcela"));
        }

        db::query!(
            "UPDATE divisao SET valor_centavos = {valor_centavos} WHERE id = {id} \
             RETURNING id, parcela_id, pessoa_id, valor_centavos, recebido_em, criado_em"
        )
        .update_returning_as::<Divisao>()
        .await?
        .ok_or_else(|| laravel::Error::msg("update de divisão não retornou linha"))
    })
    .await
}

/// Remove uma divisão.
pub async fn remover_divisao(id: i64) -> laravel::Result<()> {
    let removidas = db::query!("DELETE FROM divisao WHERE id = {id}").delete().await?;
    if removidas == 0 {
        return Err(laravel::abort_with(404, format!("Divisão {id} não encontrada")));
    }
    Ok(())
}

/// Marca uma divisão como recebida (hoje em SP) ou desfaz (null).
pub async fn marcar_recebido(id: i64, recebido: bool) -> laravel::Result<Divisao> {
    let recebido_em = if recebido { Some(hoje_em_sao_paulo()?) } else { None };
    db::query!(
        "UPDATE divisao SET recebido_em = {recebido_em} WHERE id = {id} \
         RETURNING id, parcela_id, pessoa_id, valor_centavos, recebido_em, criado_em"
    )
    .update_returning_as::<Divisao>()
    .await?
    .ok_or_else(|| laravel::abort_with(404, format!("Divisão {id} não encontrada")))
}

/// Divide a parcela em partes iguais entre as pessoas informadas (substitui as divisões atuais).
pub async fn dividir_igual(
    usuario_id: i64,
    parcela_id: i64,
    pessoa_ids: &[i64],
    incluir_minha_parte: bool,
) -> laravel::Result<Vec<DivisaoDaParcela>> {
    if pessoa_ids.is_empty() {
        return Err(laravel::abort_with(400, "Informe ao menos uma pessoa"));
    }

    db::transaction(async |_tx| {
        let parcela = travar_parcela(parcela_id).await?;
        for &pid in pessoa_ids {
            let existe =
                db::query!("SELECT id FROM pessoa WHERE id = {pid} AND user_id = {usuario_id}")
                    .scalar::<i64>()
                    .await?
                    .is_some();
            if !existe {
                return Err(laravel::abort_with(404, format!("Pessoa {pid} não encontrada")));
            }
        }

        let partes = if incluir_minha_parte {
            pessoa_ids.len() as i64 + 1
        } else {
            pessoa_ids.len() as i64
        };
        let valores = ratear(parcela.valor_centavos, partes);
        // Se a sua parte entra, ela é a 1ª fatia (que leva o resto); as pessoas pegam o resto.
        let valores_pessoas = if incluir_minha_parte { &valores[1..] } else { &valores[..] };

        db::query!("DELETE FROM divisao WHERE parcela_id = {parcela_id}").delete().await?;
        for (i, &pessoa_id) in pessoa_ids.iter().enumerate() {
            let valor = valores_pessoas[i];
            db::query!(
                "INSERT INTO divisao (parcela_id, pessoa_id, valor_centavos) \
                 VALUES ({parcela_id}, {pessoa_id}, {valor})"
            )
            .insert()
            .await?;
        }

        divisoes_da_parcela(parcela_id).await
    })
    .await
}

#[derive(Debug, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalPorPessoa {
    pub pessoa_id: i64,
    pub pessoa: String,
    pub a_receber_centavos: i64,
}

/// Pessoas com o total que devem (divisões em aberto, compra não arquivada), maior primeiro.
pub async fn totais_por_pessoa(usuario_id: i64) -> laravel::Result<Vec<TotalPorPessoa>> {
    db::query!(
        "SELECT p.id AS pessoa_id, p.nome AS pessoa, \
                coalesce(sum(CASE WHEN d.recebido_em IS NULL AND c.arquivada_em IS NULL \
                    THEN d.valor_centavos ELSE 0 END), 0)::bigint AS a_receber_centavos \
         FROM pessoa p \
         LEFT JOIN divisao d ON d.pessoa_id = p.id \
         LEFT JOIN parcela pa ON pa.id = d.parcela_id \
         LEFT JOIN compra c ON c.id = pa.compra_id \
         WHERE p.user_id = {usuario_id} \
         GROUP BY p.id, p.nome \
         ORDER BY a_receber_centavos DESC, p.nome ASC"
    )
    .select_as::<TotalPorPessoa>()
    .await
}

#[derive(Debug, db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LancamentoCartaoDaPessoa {
    pub origem: String,
    pub descricao: String,
    pub cartao: String,
    pub mes_referencia: String,
    pub numero: i64,
    pub num_parcelas: i64,
    pub valor_centavos: i64,
}

/// Lançamentos de cartão em aberto de uma pessoa (mesmos filtros de `totais_por_pessoa`).
pub async fn lancamentos_da_pessoa(pessoa_id: i64) -> laravel::Result<Vec<LancamentoCartaoDaPessoa>> {
    db::query!(
        "SELECT 'cartao'::text AS origem, c.descricao, car.nome AS cartao, f.mes_referencia, \
                p.numero, c.num_parcelas, d.valor_centavos \
         FROM divisao d \
         INNER JOIN parcela p ON p.id = d.parcela_id \
         INNER JOIN compra c ON c.id = p.compra_id \
         INNER JOIN fatura f ON f.id = p.fatura_id \
         INNER JOIN cartao car ON car.id = f.cartao_id \
         WHERE d.pessoa_id = {pessoa_id} AND d.recebido_em IS NULL AND c.arquivada_em IS NULL \
         ORDER BY d.id ASC"
    )
    .select_as::<LancamentoCartaoDaPessoa>()
    .await
}
