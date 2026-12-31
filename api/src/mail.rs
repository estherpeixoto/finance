//! E-mails da aplicação. Construímos a `Message` à mão (sem template de view): o HTML
//! vive na constante `CORPO_HTML` abaixo (tabelas + estilos inline, à prova de clientes
//! de e-mail) e os valores entram por `replace`, evitando o inferno de escapar aspas/chaves.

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
        let texto = format!(
            "Olá, {nome}!\n\n\
             Recebemos um pedido para redefinir a senha da sua conta no Minhas Finanças. \
             Abra o link abaixo para escolher uma nova senha:\n\n\
             {url}\n\n\
             O link vale por {minutos} minutos. Depois disso, é só pedir um novo.\n\n\
             Se não foi você, pode ignorar este e-mail — sua senha continua a mesma.",
            nome = self.nome,
            url = self.url,
            minutos = self.minutos,
        );

        // Insere os valores no template. O nome (que, embora venha de fonte confiável,
        // escapamos por garantia) entra por último para não ser reinterpretado.
        let html = CORPO_HTML
            .replace("{{URL}}", &self.url)
            .replace("{{MINUTOS}}", &self.minutos.to_string())
            .replace("{{NOME}}", &escapar_html(&self.nome));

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

/// Template do e-mail. Paleta e marca espelham o app (`app/assets/css/main.css`):
/// acento `#0b6b5c`, canvas `#f1f4f6`, hero `#14181f`, fonte Inter. Layout em tabelas
/// com estilos inline (clientes de e-mail ignoram `<style>`/CSS externo); botão com
/// fallback VML para o Outlook. Marcadores `{{NOME}}`, `{{URL}}`, `{{MINUTOS}}`.
const CORPO_HTML: &str = r##"<!DOCTYPE html>
<html lang="pt-BR" xmlns="http://www.w3.org/1999/xhtml" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="X-UA-Compatible" content="IE=edge">
<meta name="color-scheme" content="light dark">
<meta name="supported-color-schemes" content="light dark">
<title>Redefinir sua senha — Minhas Finanças</title>
<!--[if mso]>
<style type="text/css">body,table,td,a{font-family:'Segoe UI',Arial,sans-serif !important;}</style>
<![endif]-->
</head>
<body style="margin:0;padding:0;background-color:#f1f4f6;-webkit-font-smoothing:antialiased;">
<div style="display:none;max-height:0;overflow:hidden;opacity:0;mso-hide:all;">Crie uma nova senha para sua conta no Minhas Finanças — o link vale por {{MINUTOS}} minutos.</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="background-color:#f1f4f6;">
<tr>
<td align="center" style="padding:32px 16px;">
<table role="presentation" width="600" cellpadding="0" cellspacing="0" border="0" style="width:600px;max-width:600px;">

<!-- Cabeçalho (hero escuro, igual ao app) -->
<tr>
<td style="background-color:#14181f;border-radius:16px 16px 0 0;padding:26px 36px;">
<table role="presentation" cellpadding="0" cellspacing="0" border="0">
<tr>
<td style="padding-right:10px;vertical-align:middle;" width="12">
<div style="width:12px;height:12px;border-radius:4px;background-color:#9fe3d4;font-size:0;line-height:0;">&nbsp;</div>
</td>
<td style="vertical-align:middle;font-family:Inter,'Segoe UI',Arial,sans-serif;font-size:16px;font-weight:700;color:#ffffff;letter-spacing:0.2px;">Minhas Finanças</td>
</tr>
</table>
</td>
</tr>

<!-- Corpo -->
<tr>
<td style="background-color:#ffffff;border-left:1px solid #e4e8ee;border-right:1px solid #e4e8ee;padding:40px 36px 8px;font-family:Inter,'Segoe UI',Arial,sans-serif;">
<h1 style="margin:0 0 20px;font-size:22px;line-height:1.3;font-weight:700;color:#14181f;">Redefinir sua senha</h1>
<p style="margin:0 0 16px;font-size:15px;line-height:1.6;color:#14181f;">Olá, {{NOME}}!</p>
<p style="margin:0 0 28px;font-size:15px;line-height:1.6;color:#5b6472;">Recebemos um pedido para redefinir a senha da sua conta no <strong style="color:#14181f;">Minhas Finanças</strong>. Clique no botão abaixo para escolher uma nova senha.</p>

<!-- Botão (com fallback VML p/ Outlook) -->
<table role="presentation" cellpadding="0" cellspacing="0" border="0" style="margin:0 0 28px;">
<tr>
<td align="left">
<!--[if mso]>
<v:roundrect xmlns:v="urn:schemas-microsoft-com:vml" xmlns:w="urn:schemas-microsoft-com:office:word" href="{{URL}}" style="height:48px;v-text-anchor:middle;width:230px;" arcsize="21%" strokecolor="#0b6b5c" fillcolor="#0b6b5c">
<w:anchorlock/>
<center style="color:#ffffff;font-family:'Segoe UI',Arial,sans-serif;font-size:15px;font-weight:600;">Redefinir minha senha</center>
</v:roundrect>
<![endif]-->
<!--[if !mso]><!-->
<a href="{{URL}}" target="_blank" style="display:inline-block;padding:14px 30px;font-family:Inter,'Segoe UI',Arial,sans-serif;font-size:15px;font-weight:600;line-height:1;color:#ffffff;text-decoration:none;border-radius:10px;background-color:#0b6b5c;">Redefinir minha senha</a>
<!--<![endif]-->
</td>
</tr>
</table>

<!-- Prazo -->
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" style="margin:0 0 24px;">
<tr>
<td style="background-color:#ddf3ee;border-radius:10px;padding:12px 16px;font-family:Inter,'Segoe UI',Arial,sans-serif;font-size:13px;line-height:1.5;color:#08493f;">⏱&nbsp; O link vale por <strong>{{MINUTOS}} minutos</strong>. Depois disso, é só pedir um novo.</td>
</tr>
</table>

<p style="margin:0 0 6px;font-size:13px;line-height:1.6;color:#8a94a3;">Se o botão não funcionar, copie e cole este endereço no navegador:</p>
<p style="margin:0 0 20px;font-size:13px;line-height:1.6;word-break:break-all;"><a href="{{URL}}" target="_blank" style="color:#0b6b5c;text-decoration:underline;">{{URL}}</a></p>
</td>
</tr>

<!-- Nota de segurança -->
<tr>
<td style="background-color:#ffffff;border-left:1px solid #e4e8ee;border-right:1px solid #e4e8ee;border-bottom:1px solid #e4e8ee;border-radius:0 0 16px 16px;padding:0 36px 32px;font-family:Inter,'Segoe UI',Arial,sans-serif;">
<div style="border-top:1px solid #e4e8ee;padding-top:20px;">
<p style="margin:0;font-size:13px;line-height:1.6;color:#8a94a3;">Se não foi você que pediu, pode ignorar este e-mail com tranquilidade — sua senha continua a mesma.</p>
</div>
</td>
</tr>

<!-- Rodapé -->
<tr>
<td style="padding:24px 36px;text-align:center;font-family:Inter,'Segoe UI',Arial,sans-serif;font-size:12px;line-height:1.5;color:#8a94a3;">
Minhas Finanças · e-mail automático, por favor não responda.
</td>
</tr>

</table>
</td>
</tr>
</table>
</body>
</html>"##;
