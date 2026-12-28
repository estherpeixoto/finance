//! E-mails da aplicação. Construímos a `Message` à mão (sem template de view) para manter
//! tudo num lugar só e não criar `resources/views/mail/*`.

use laravel::mail::{Mailable, Message};

/// E-mail com o link de redefinição de senha. O `url` já vem montado pelo handler
/// apontando para o front (`FRONT_URL`), com `token` e `email` percent-encoded.
pub struct RedefinirSenhaEmail {
    pub nome: String,
    pub url: String,
    pub minutos: i64,
}

impl Mailable for RedefinirSenhaEmail {
    fn build(&self) -> laravel::Result<Message> {
        let nome = escapar_html(&self.nome);
        let texto = format!(
            "Olá, {nome}!\n\n\
             Recebemos um pedido para redefinir a senha da sua conta no Minhas Finanças. \
             Abra o link abaixo para escolher uma nova senha:\n\n\
             {url}\n\n\
             O link vale por {minutos} minutos. Se não foi você, pode ignorar este e-mail.",
            nome = self.nome,
            url = self.url,
            minutos = self.minutos,
        );
        let html = format!(
            "<p>Olá, {nome}!</p>\
             <p>Recebemos um pedido para redefinir a senha da sua conta no Minhas Finanças.</p>\
             <p><a href=\"{url}\">Redefinir minha senha</a></p>\
             <p>O link vale por {minutos} minutos. Se não foi você, pode ignorar este e-mail.</p>",
            nome = nome,
            url = self.url,
            minutos = self.minutos,
        );

        Ok(Message::new()
            .subject("Redefinir sua senha — Minhas Finanças")
            .html(html)
            .text(texto))
    }
}

/// Escapa os caracteres perigosos para o corpo HTML (o nome é definido no console, mas
/// escapar é barato e evita qualquer surpresa). O `url` já é seguro (componentes
/// percent-encoded), então não entra aqui.
fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
