//! Multiusuário: cada registro de domínio passa a ter um dono.
//!
//! Só as três **raízes de posse** ganham `user_id` (`cartao`, `pessoa`, `conta_fixa`); o resto
//! deriva o dono por FK (`fatura`/`compra`→`cartao`, `parcela`→`compra`, `divisao`→`parcela`,
//! `conta_mensal`→`conta_fixa`, `divisao_conta`→`conta_mensal`). `categoria` e `importadores` são
//! referência global.
//!
//! A coluna entra **nullable** para aceitar as linhas que já existem (sem dono) — elas são adotadas
//! depois pelo comando `dados:adotar`. Um `CHECK (... IS NOT NULL) NOT VALID` deixa as linhas atuais
//! passarem mas rejeita qualquer INSERT novo sem dono, para um INSERT esquecido não virar linha
//! invisível. Depois da adoção dá para `VALIDATE CONSTRAINT`.
//!
//! Uniques globais viram compostos por dono: `pessoa.nome` → `(user_id, nome)`,
//! `conta_fixa.descricao` → `(user_id, descricao)`, `compra.importacao_chave` →
//! `(cartao_id, importacao_chave)` (o cartão carrega o dono).

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // cartao: raiz de posse.
    tx.schema()
        .alter("cartao", |table| {
            table.foreign_id("user_id").nullable().references("users");
            table.index(["user_id"]);
        })
        .await?;

    // pessoa: raiz; o nome passa a ser único por dono.
    tx.schema()
        .alter("pessoa", |table| {
            table.foreign_id("user_id").nullable().references("users");
            table.drop_unique(["nome"]);
            table.unique(["user_id", "nome"]).name("pessoa_user_nome_unico");
        })
        .await?;

    // conta_fixa: raiz; a descrição passa a ser única por dono.
    tx.schema()
        .alter("conta_fixa", |table| {
            table.foreign_id("user_id").nullable().references("users");
            table.drop_unique(["descricao"]);
            table.unique(["user_id", "descricao"]).name("conta_fixa_user_descricao_unico");
        })
        .await?;

    // compra: dedup de importação passa a ser por cartão (que carrega o dono).
    tx.schema()
        .alter("compra", |table| {
            table.drop_unique(["importacao_chave"]);
            table.unique(["cartao_id", "importacao_chave"]).name("compra_cartao_importacao_unico");
        })
        .await?;

    // Checks NOT VALID (Postgres): aceitam as linhas órfãs atuais, barram INSERT novo sem dono.
    // `tx.query` exige `&'static str`, então os três são literais (nada de dono fica invisível).
    tx.query(
        "ALTER TABLE cartao ADD CONSTRAINT cartao_user_id_not_null \
         CHECK (user_id IS NOT NULL) NOT VALID",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE pessoa ADD CONSTRAINT pessoa_user_id_not_null \
         CHECK (user_id IS NOT NULL) NOT VALID",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE conta_fixa ADD CONSTRAINT conta_fixa_user_id_not_null \
         CHECK (user_id IS NOT NULL) NOT VALID",
    )
    .statement()
    .await?;

    Ok(())
}
