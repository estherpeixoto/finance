//! Checagens de posse (multiusuário). Cada registro de domínio pertence a um usuário:
//! direto nas raízes (`cartao`, `pessoa`, `conta_fixa`) e por FK nas derivadas. Estes
//! helpers garantem, no handler, que o id acessado é do usuário logado — senão **404**
//! (preferir 404 a 403 para não revelar a existência de dado de outro dono).

use laravel::db;

fn garantir(achou: Option<i64>, nao_encontrado: &'static str) -> laravel::Result<()> {
    if achou.is_some() {
        Ok(())
    } else {
        Err(laravel::abort_with(404, nao_encontrado))
    }
}

pub async fn cartao(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!("SELECT 1 FROM cartao WHERE id = {id} AND user_id = {usuario_id}")
        .scalar::<i64>()
        .await?;
    garantir(achou, "Cartão não encontrado")
}

pub async fn pessoa(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!("SELECT 1 FROM pessoa WHERE id = {id} AND user_id = {usuario_id}")
        .scalar::<i64>()
        .await?;
    garantir(achou, "Pessoa não encontrada")
}

pub async fn conta_fixa(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!("SELECT 1 FROM conta_fixa WHERE id = {id} AND user_id = {usuario_id}")
        .scalar::<i64>()
        .await?;
    garantir(achou, "Conta não encontrada")
}

pub async fn fatura(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM fatura f INNER JOIN cartao c ON c.id = f.cartao_id \
         WHERE f.id = {id} AND c.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Fatura não encontrada")
}

pub async fn compra(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM compra c INNER JOIN cartao ca ON ca.id = c.cartao_id \
         WHERE c.id = {id} AND ca.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Compra não encontrada")
}

pub async fn parcela(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM parcela p \
         INNER JOIN compra c ON c.id = p.compra_id \
         INNER JOIN cartao ca ON ca.id = c.cartao_id \
         WHERE p.id = {id} AND ca.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Lançamento não encontrado")
}

pub async fn divisao(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM divisao d \
         INNER JOIN parcela p ON p.id = d.parcela_id \
         INNER JOIN compra c ON c.id = p.compra_id \
         INNER JOIN cartao ca ON ca.id = c.cartao_id \
         WHERE d.id = {id} AND ca.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Divisão não encontrada")
}

pub async fn conta_mensal(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM conta_mensal cm INNER JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id \
         WHERE cm.id = {id} AND cf.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Conta não encontrada")
}

pub async fn divisao_conta(id: i64, usuario_id: i64) -> laravel::Result<()> {
    let achou = db::query!(
        "SELECT 1 FROM divisao_conta dc \
         INNER JOIN conta_mensal cm ON cm.id = dc.conta_mensal_id \
         INNER JOIN conta_fixa cf ON cf.id = cm.conta_fixa_id \
         WHERE dc.id = {id} AND cf.user_id = {usuario_id}"
    )
    .scalar::<i64>()
    .await?;
    garantir(achou, "Divisão não encontrada")
}
