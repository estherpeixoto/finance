//! Comandos de usuário (multiusuário). Não há cadastro público: as contas são criadas
//! por aqui (`usuario:criar`), a senha é trocada por aqui (`usuario:senha`) e os dados que
//! já existiam no banco (importados do SQLite) são adotados por um usuário (`dados:adotar`).

use laravel::console::{Console, command};
use laravel::db;
use laravel::model::{create, update};

use crate::models::User;

/// Cria um usuário (login do app). Ex.: `usuario:criar esther@exemplo.com --nome Esther`.
/// Em produção é assim que nasce o primeiro admin: `usuario:criar <email> --admin`.
#[command("usuario:criar")]
pub async fn criar(
    /// E-mail de login
    email: String,
    /// Nome exibido
    #[arg(long)]
    nome: Option<String>,
    /// Senha (se omitida, é perguntada)
    #[arg(long)]
    password: Option<String>,
    /// Cria já como admin (acesso à rotina de cadastro de usuários)
    #[arg(long)]
    admin: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    if email.is_empty() {
        console.error("Informe o e-mail.");
        return Ok(());
    }
    if User::first_where(User::email.eq(&email)).await?.is_some() {
        console.error(format!("Já existe um usuário com o e-mail {email}."));
        return Ok(());
    }

    let nome = match nome {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => console.ask("Nome do usuário?").required(true).await?,
    };
    let senha = match password {
        Some(p) => p,
        None => console.password("Senha").required(true).await?,
    };

    create!(User { name: &nome, email: &email, password: &senha, is_admin: admin }).await?;
    console.success(format!("Usuário {email} criado{}.", if admin { " (admin)" } else { "" }));
    Ok(())
}

/// Promove um usuário a admin (ou rebaixa com `--remover`). Ex.: `usuario:admin esther@exemplo.com`.
#[command("usuario:admin")]
pub async fn admin(
    /// E-mail do usuário
    email: String,
    /// Tira o papel de admin em vez de dar
    #[arg(long)]
    remover: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("Usuário {email} não encontrado."));
        return Ok(());
    };

    let virar_admin = !remover;
    update!(user { is_admin: virar_admin }).await?;
    if virar_admin {
        console.success(format!("{email} agora é admin."));
    } else {
        console.success(format!("{email} não é mais admin."));
    }
    Ok(())
}

/// Troca a senha de um usuário pelo servidor. Ex.: `usuario:senha esther@exemplo.com`.
#[command("usuario:senha")]
pub async fn senha(
    /// E-mail do usuário
    email: String,
    /// Nova senha (se omitida, é perguntada)
    #[arg(long)]
    password: Option<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let Some(mut user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("Usuário {email} não encontrado."));
        return Ok(());
    };

    let nova = match password {
        Some(p) => p,
        None => console.password("Nova senha").required(true).await?,
    };
    // Trocar a senha pelo servidor também encerra a senha provisória.
    update!(user { password: &nova, must_change_password: false }).await?;
    console.success(format!("Senha de {email} atualizada."));
    Ok(())
}

/// Dá as linhas órfãs (sem dono, do corte antigo) a um usuário. Idempotente.
/// Ex.: `dados:adotar esther@exemplo.com`.
#[command("dados:adotar")]
pub async fn adotar(
    /// E-mail do usuário que recebe os dados
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let Some(user) = User::first_where(User::email.eq(&email)).await? else {
        console.error(format!("Usuário {email} não encontrado."));
        return Ok(());
    };
    let uid = user.id as i64;

    let cartoes = db::query!("UPDATE cartao SET user_id = {uid} WHERE user_id IS NULL")
        .update()
        .await?;
    let pessoas = db::query!("UPDATE pessoa SET user_id = {uid} WHERE user_id IS NULL")
        .update()
        .await?;
    let contas = db::query!("UPDATE conta_fixa SET user_id = {uid} WHERE user_id IS NULL")
        .update()
        .await?;

    console.success(format!(
        "Adotados por {email}: {cartoes} cartão(ões), {pessoas} pessoa(s), {contas} conta(s) fixa(s)."
    ));
    Ok(())
}
