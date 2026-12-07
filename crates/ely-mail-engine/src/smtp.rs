use std::{
    io,
    pin::Pin,
    task::{Context, Poll},
    time::Duration,
};

use crate::{Extension, Stage};
use base64::{Engine, engine::general_purpose::STANDARD};
use mail_send::{
    Credentials, Error as SendError, SmtpClient,
    smtp::{AssertReply, message::Parameters},
};
use smtp_proto::{AUTH_CRAM_MD5, AUTH_DIGEST_MD5, AUTH_LOGIN, AUTH_PLAIN, EhloResponse};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio_rustls::TlsConnector;

use crate::{
    Error, Result,
    net::{self, Login, Secret, Security, Server, Stream, within},
};

/// EHLO name: an address literal, so no host name leaks.
const HELLO: &str = "[127.0.0.1]";
const WAIT: Duration = Duration::from_secs(60);

/// A logged-in SMTP session over TLS.
pub struct Smtp {
    client: SmtpClient<Ends<Stream>>,
    /// The server takes UTF-8 addresses (SMTPUTF8).
    utf8: bool,
    /// The server takes 8-bit bodies (8BITMIME).
    eight: bool,
    /// RFC 1870: the largest message it takes.
    limit: Option<u64>,
}

impl Smtp {
    pub async fn connect(server: &Server, login: &Login, tls: &TlsConnector) -> Result<Self> {
        let tcp = net::tcp(server, tls).await?;
        let mut client = match server.security {
            Security::Tls => {
                let mut client = smtp(net::tls(tcp, server, tls).await?);
                greeting(&mut client).await?;
                client
            }
            Security::StartTls => {
                let mut plain = smtp(tcp);
                greeting(&mut plain).await?;
                let hello = within(Stage::Greeting, plain.ehlo(HELLO))
                    .await?
                    .map_err(lost(&plain, Stage::Greeting))?;
                if !hello.has_capability(smtp_proto::EXT_START_TLS) {
                    return Err(Error::Unsupported(crate::Extension::StartTls));
                }
                // One budget for the command and the handshake.
                let upgraded = within(Stage::StartingTls, async move {
                    plain
                        .cmd(b"STARTTLS\r\n")
                        .await
                        .map_err(lost(&plain, Stage::StartingTls))?
                        .assert_positive_completion()
                        .map_err(lost(&plain, Stage::StartingTls))?;
                    net::tls(plain.stream.inner, server, tls).await
                });
                smtp(upgraded.await??)
            }
        };
        let hello = within(Stage::Greeting, client.capabilities(HELLO, false))
            .await?
            .map_err(lost(&client, Stage::Greeting))?;
        match &login.secret {
            Secret::Password(password) => {
                let credentials = Credentials::Plain {
                    username: login.user.clone(),
                    secret: password.clone(),
                };
                within(
                    Stage::LoggingIn,
                    each_mechanism(&mut client, &credentials, &hello),
                )
                .await??;
            }
            Secret::Token(token) => {
                if hello.auth_mechanisms & smtp_proto::AUTH_XOAUTH2 == 0 {
                    return Err(Error::Unsupported(Extension::XOauth2));
                }
                within(
                    Stage::LoggingIn,
                    xoauth2(&mut client, &login.xoauth2(token)),
                )
                .await??;
            }
        }
        log::info!("mail: SMTP login on {}", server.host);
        let utf8 = hello.has_capability(smtp_proto::EXT_SMTP_UTF8);
        let eight = hello.has_capability(smtp_proto::EXT_8BIT_MIME);
        // SIZE 0 is no fixed limit.
        let limit = match hello.has_capability(smtp_proto::EXT_SIZE) && hello.size > 0 {
            true => Some(hello.size as u64),
            false => None,
        };
        Ok(Self {
            client,
            utf8,
            eight,
            limit,
        })
    }

    pub fn limit(&self) -> Option<u64> {
        self.limit
    }

    /// Hands one message to the server for these recipients.
    pub async fn send(&mut self, from: &str, to: &[String], message: &[u8]) -> Result<()> {
        if to.is_empty() {
            return Err(Error::Invalid("a message needs a recipient".into()));
        }
        for email in to.iter().map(String::as_str).chain([from]) {
            mailbox(email)?;
        }
        if let Some(limit) = self.limit
            && message.len() as u64 > limit
        {
            let size = message.len() as u64;
            return Err(Error::TooLarge { size, limit });
        }
        let data = data(message)?;
        let headers = crate::mime::utf8_headers(message)?;
        let mut params = Parameters::new();
        let body = message
            .windows(4)
            .position(|end| end == b"\r\n\r\n")
            .map_or(&[][..], |at| &message[at..]);
        if !body.is_ascii() {
            if !self.eight {
                return Err(Error::Unsupported(Extension::EightBitMime));
            }
            params.add(("BODY", "8BITMIME"));
        }
        if !from.is_ascii() || to.iter().any(|to| !to.is_ascii()) || headers {
            if !self.utf8 {
                return Err(Error::Unsupported(Extension::SmtpUtf8));
            }
            params.add("SMTPUTF8");
        }
        let handed = within(Stage::Sending, async {
            self.client.mail_from(from, &params).await?;
            for to in to {
                self.client.rcpt_to(to, &Parameters::new()).await?;
            }
            self.client.cmd(b"DATA\r\n").await?.assert_code(354)?;
            self.client.stream.write_all(&data).await?;
            Ok::<_, SendError>(())
        })
        .await?;
        match handed {
            Err(SendError::UnexpectedReply(reply)) => return Err(refusal(reply)),
            other => other.map_err(lost(&self.client, Stage::Sending))?,
        }
        // The final dot may be out already.
        match within(Stage::Sending, self.client.stream.flush()).await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                return Err(Error::Unsure(Box::new(lost(&self.client, Stage::Sending)(
                    SendError::Io(err),
                ))));
            }
            Err(err) => return Err(Error::Unsure(Box::new(err))),
        }
        // The message is out; a lost answer leaves it unknown.
        let answer = match within(Stage::WaitingToAccept, self.client.read()).await {
            Ok(Ok(answer)) => answer,
            Ok(Err(err)) => {
                return Err(Error::Unsure(Box::new(lost(
                    &self.client,
                    Stage::WaitingToAccept,
                )(err))));
            }
            Err(err) => return Err(Error::Unsure(Box::new(err))),
        };
        if let Err(SendError::UnexpectedReply(reply)) = answer.assert_positive_completion() {
            return Err(refusal(reply));
        }
        log::info!("mail: SMTP accepted a message for {} recipients", to.len());
        Ok(())
    }

    pub async fn quit(mut self) -> Result<()> {
        let said = within(Stage::LoggingOut, async {
            self.client
                .cmd(b"QUIT\r\n")
                .await?
                .assert_positive_completion()
        })
        .await?;
        said.map_err(lost(&self.client, Stage::LoggingOut))
    }
}

/// The transaction stays open; only QUIT follows.
fn refusal(reply: smtp_proto::Response<String>) -> Error {
    Error::Server(format!("{} {}", reply.code(), reply.message()))
}

fn smtp<T: AsyncRead + AsyncWrite + Unpin>(stream: T) -> SmtpClient<Ends<T>> {
    SmtpClient {
        stream: Ends {
            inner: stream,
            ended: false,
        },
        timeout: WAIT,
    }
}

/// A stream that notes the server closing it.
pub(crate) struct Ends<T> {
    inner: T,
    ended: bool,
}

impl<T: AsyncRead + Unpin> AsyncRead for Ends<T> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        let polled = Pin::new(&mut self.inner).poll_read(cx, buf);
        // Nothing read into room left: end of stream.
        if matches!(polled, Poll::Ready(Ok(())))
            && buf.filled().len() == before
            && buf.remaining() > 0
        {
            self.ended = true;
        }
        polled
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Ends<T> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

async fn greeting<T>(client: &mut SmtpClient<Ends<T>>) -> Result<()>
where
    T: AsyncRead + AsyncWrite + Unpin,
{
    let reply = within(Stage::WaitingForGreeting, client.read())
        .await?
        .map_err(lost(client, Stage::WaitingForGreeting))?;
    reply
        .assert_positive_completion()
        .map_err(lost(client, Stage::WaitingForGreeting))
}

/// Gmail's exchange: an error challenge draws an empty line.
async fn xoauth2<T>(client: &mut SmtpClient<Ends<T>>, initial: &str) -> Result<()>
where
    T: AsyncRead + AsyncWrite + Unpin,
{
    let command = format!("AUTH XOAUTH2 {}\r\n", STANDARD.encode(initial));
    let mut reply = client
        .cmd(command)
        .await
        .map_err(lost(client, Stage::LoggingIn))?;
    if reply.code() == 334 {
        reply = client
            .cmd("\r\n")
            .await
            .map_err(lost(client, Stage::LoggingIn))?;
    }
    match reply.code() {
        235 => Ok(()),
        code => Err(answered(code, reply.message())),
    }
}

/// RFC 4954: 535 refuses the credentials, 534 the only mechanism.
fn answered(code: u16, message: &str) -> Error {
    match code {
        534 | 535 => Error::Rejected(format!("{code} {message}")),
        _ => Error::Server(format!("{code} {message}")),
    }
}

/// RFC 5321 §4.5.2: a leading dot doubles.
fn data(message: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(message.len() + 8);
    let mut start = true;
    for (at, &byte) in message.iter().enumerate() {
        let bare = match byte {
            b'\r' => message.get(at + 1) != Some(&b'\n'),
            b'\n' => at == 0 || message[at - 1] != b'\r',
            _ => false,
        };
        if bare {
            return Err(Error::Invalid("the message has a bare CR or LF".into()));
        }
        if start && byte == b'.' {
            out.push(b'.');
        }
        out.push(byte);
        start = byte == b'\n';
    }
    if !out.is_empty() && !out.ends_with(b"\r\n") {
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(b".\r\n");
    Ok(out)
}

/// RFC 5321 §4.1.2 Mailbox, with RFC 6531 UTF-8.
pub(crate) fn mailbox(email: &str) -> Result<()> {
    let readable = email.rsplit_once('@').is_some_and(|(local, domain)| {
        let local = match local
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
        {
            Some(inner) => quoted(inner),
            None => dotted(local),
        };
        local && domain_ok(domain)
    });
    if !readable {
        return Err(Error::NotAddress(email.to_owned()));
    }
    Ok(())
}

fn quoted(inner: &str) -> bool {
    let mut chars = inner.chars();
    while let Some(char) = chars.next() {
        let fine = match char {
            '\\' => chars.next().is_some_and(|next| matches!(next, ' '..='~')),
            '"' => false,
            ' '..='~' => true,
            _ => !char.is_ascii(),
        };
        if !fine {
            return false;
        }
    }
    true
}

fn dotted(local: &str) -> bool {
    let atext = |char: char| {
        char.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~".contains(char) || !char.is_ascii()
    };
    local
        .split('.')
        .all(|atom| !atom.is_empty() && atom.chars().all(atext))
}

fn domain_ok(domain: &str) -> bool {
    if let Some(literal) = domain
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return !literal.is_empty()
            && literal
                .bytes()
                .all(|byte| matches!(byte, 33..=90 | 94..=126));
    }
    domain.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|char| char.is_ascii_alphanumeric() || char == '-' || !char.is_ascii())
    })
}

/// Strongest first; refused only if every mechanism refuses.
async fn each_mechanism<T>(
    client: &mut SmtpClient<Ends<T>>,
    credentials: &Credentials<String>,
    hello: &EhloResponse<String>,
) -> Result<()>
where
    T: AsyncRead + AsyncWrite + Unpin,
{
    let mut left =
        hello.auth_mechanisms & (AUTH_CRAM_MD5 | AUTH_DIGEST_MD5 | AUTH_LOGIN | AUTH_PLAIN);
    let mut kept: Option<Error> = None;
    while left != 0 {
        let mechanism = 1 << (63 - left.leading_zeros());
        left ^= mechanism;
        // Mail-send keeps only the last answer.
        let mut one = hello.clone();
        one.auth_mechanisms = mechanism;
        match client.authenticate(credentials, &one).await {
            Ok(_) => return Ok(()),
            Err(SendError::AuthenticationFailed(reply)) => {
                let answer = answered(reply.code(), reply.message());
                // Any other answer outranks a refusal.
                if kept
                    .as_ref()
                    .is_none_or(|kept| matches!(kept, Error::Rejected(_)))
                {
                    kept = Some(answer);
                }
                // Refused, closing, or an exchange left open: no more AUTH.
                if matches!(reply.code(), 535 | 421 | 334) {
                    break;
                }
            }
            Err(SendError::UnsupportedAuthMechanism) => {}
            Err(other) => return Err(lost(client, Stage::LoggingIn)(other)),
        }
    }
    Err(kept.unwrap_or(Error::Unsupported(Extension::Auth)))
}

/// The only mapper: it sees whether the server closed.
fn lost<T: AsyncRead + AsyncWrite + Unpin>(
    client: &SmtpClient<Ends<T>>,
    stage: Stage,
) -> impl Fn(SendError) -> Error {
    let ended = client.stream.ended;
    move |err| mapped(stage, ended, err)
}

/// Mail-send's own timer names the step it ran in.
fn mapped(stage: Stage, ended: bool, err: SendError) -> Error {
    match err {
        SendError::UnparseableReply if ended => Error::Closed(stage),
        SendError::Io(err) if net::dropped(&err) => Error::Closed(stage),
        SendError::Io(err) => Error::Connect(err),
        SendError::Tls(err) => Error::Tls(err.to_string()),
        SendError::Timeout => Error::Timeout(stage),
        SendError::UnexpectedReply(reply) => {
            Error::Server(format!("{} {}", reply.code(), reply.message()))
        }
        other => Error::Protocol(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_sends_own_timeout_keeps_the_step() {
        let quiet = |error| match error {
            Error::Timeout(stage) => stage,
            other => panic!("not a timeout: {other}"),
        };
        assert_eq!(
            quiet(mapped(Stage::StartingTls, false, SendError::Timeout)),
            Stage::StartingTls
        );
    }
}
