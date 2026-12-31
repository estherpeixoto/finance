//! Rotina restrita de usuários (só admin). Lista, cadastra, edita e ativa/desativa contas.
//! Os usuários criados aqui nascem **não-admin** e com **senha provisória** (trocam no 1º
//! login). As rotas ficam atrás de `Authenticate` + `exige_senha_definitiva` + `exige_admin`,
//! então aqui o chamador já é um admin com senha definitiva.

use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsuarioAdmin {
    pub id: i64,
    pub nome: String,
    pub email: String,
    pub admin: bool,
    pub ativo: bool,
    /// Ainda com senha provisória (vai trocar no 1º login).
    pub trocar_senha: bool,
}

impl From<&User> for UsuarioAdmin {
    fn from(user: &User) -> Self {
        UsuarioAdmin {
            id: user.id as i64,
            nome: user.name.clone(),
            email: user.email.clone(),
            admin: user.is_admin,
            ativo: user.disabled_at.is_none(),
            trocar_senha: user.must_change_password,
        }
    }
}

/// Lista todos os usuários, mais antigos primeiro.
pub async fn index() -> laravel::Result<Json<Vec<UsuarioAdmin>>> {
    let usuarios = User::query().order_by(User::id).get().await?;
    Ok(Json(usuarios.iter().map(UsuarioAdmin::from).collect()))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NovoUsuario {
    #[validate(required, max_length(120))]
    nome: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
}

/// Cadastra um usuário comum (nunca admin) com senha provisória. O campo `admin` do corpo,
/// se vier, é ignorado: a struct não o lê.
pub async fn store(form: Valid<NovoUsuario>) -> laravel::Result<Created<UsuarioAdmin>> {
    let user = create!(User {
        name: &form.nome,
        email: &form.email,
        password: &form.password,
        must_change_password: true,
        is_admin: false,
    })
    .await?;

    Ok(Created((&user).into()))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditarUsuario {
    #[validate(required, max_length(120))]
    nome: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = route("id")))]
    email: String,
}

/// Edita nome e e-mail de um usuário. Não mexe no papel nem na senha.
pub async fn update(
    Params(id): Params<i64>,
    form: Valid<EditarUsuario>,
) -> laravel::Result<Json<UsuarioAdmin>> {
    let mut user = User::find(id)
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Usuário não encontrado"))?;

    update!(user { name: &form.nome, email: &form.email }).await?;
    Ok(Json((&user).into()))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Ativacao {
    ativo: bool,
}

/// Ativa ou desativa uma conta (`disabled_at`). Não dá para desativar a si mesmo (evita o
/// admin se trancar para fora). Desativar faz efeito na próxima requisição do alvo, que o
/// `bloqueia_desativado` barra com 401.
pub async fn ativacao(
    admin: Authenticated<User>,
    Params(id): Params<i64>,
    form: Valid<Ativacao>,
) -> laravel::Result<Json<UsuarioAdmin>> {
    if id == admin.id as i64 && !form.ativo {
        return Err(laravel::abort_with(422, "Você não pode desativar a sua própria conta."));
    }

    let mut user = User::find(id)
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Usuário não encontrado"))?;

    if form.ativo {
        update!(user { disabled_at: None::<Timestamp> }).await?;
    } else {
        update!(user { disabled_at: laravel::now() }).await?;
    }
    Ok(Json((&user).into()))
}
