//! An account's servers and how it signs in (MAIL-01, 02).

use serde::{Deserialize, Serialize};

use crate::{Error, Imap, Login, Pop, Result, Secret, Server, Smtp, TlsConnector, oauth};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Imap,
    /// `keep` leaves each message on the server (§12.3).
    Pop {
        keep: bool,
    },
}

/// A password, or OAuth with one provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    Password,
    /// Gmail by OAuth, as 0.1.10 added it; app passwords since.
    Google,
    Microsoft,
}

impl Auth {
    /// The OAuth server; None for a password.
    pub fn provider(self) -> Option<Result<oauth::Provider>> {
        match self {
            Auth::Password => None,
            Auth::Google => Some(Err(Error::SignInAgain(
                "Gmail now signs in with an app password; remove this account and add it again"
                    .into(),
            ))),
            Auth::Microsoft => Some(oauth::microsoft()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Stored")]
pub struct Account {
    pub address: String,
    pub user: String,
    pub auth: Auth,
    pub protocol: Protocol,
    pub incoming: Server,
    pub outgoing: Server,
    /// The vault name of its password or refresh token.
    pub secret: String,
}

/// Settings as saved; before v19 they had no vault name.
#[derive(Deserialize)]
struct Stored {
    address: String,
    user: String,
    auth: Auth,
    protocol: Protocol,
    incoming: Server,
    outgoing: Server,
    secret: Option<String>,
}

impl From<Stored> for Account {
    fn from(it: Stored) -> Self {
        let secret = it
            .secret
            .unwrap_or_else(|| format!("account:{}", it.address));
        Self {
            address: it.address,
            user: it.user,
            auth: it.auth,
            protocol: it.protocol,
            incoming: it.incoming,
            outgoing: it.outgoing,
            secret,
        }
    }
}

/// What each server answered.
pub struct Checked {
    pub incoming: Result<()>,
    pub outgoing: Result<()>,
}

impl Checked {
    pub fn passed(&self) -> bool {
        self.incoming.is_ok() && self.outgoing.is_ok()
    }

    /// Receiving works; the outgoing server refused the login.
    pub fn receives_only(&self) -> bool {
        self.incoming.is_ok() && matches!(self.outgoing, Err(Error::Rejected(_)))
    }
}

/// The SMTP reply code an answer starts with.
fn reply_code(text: &str) -> Option<u16> {
    text.split(' ')
        .next()?
        .parse()
        .ok()
        .filter(|code| (200..600).contains(code))
}

impl Account {
    /// A new account's vault name, per address and server.
    pub fn secret_for(address: &str, incoming: &Server) -> String {
        format!(
            "account:{}:{}",
            address.to_ascii_lowercase(),
            incoming.host.to_ascii_lowercase()
        )
    }

    /// One address on one incoming server is one account.
    pub fn same(&self, other: &Account) -> bool {
        self.address.eq_ignore_ascii_case(&other.address)
            && self
                .incoming
                .host
                .eq_ignore_ascii_case(&other.incoming.host)
    }

    /// Refuses what no server could carry.
    pub fn valid(&self) -> Result<()> {
        crate::smtp::mailbox(&self.address)?;
        if self.user.is_empty() || self.user.contains(['\r', '\n']) {
            return Err(Error::Invalid("a user name on one line is needed".into()));
        }
        for server in [&self.incoming, &self.outgoing] {
            if server.host.is_empty() || server.host.contains(char::is_whitespace) {
                return Err(Error::Invalid(format!("a server host: {:?}", server.host)));
            }
            if server.port == 0 {
                return Err(Error::Invalid("port 0".into()));
            }
        }
        Ok(())
    }

    pub fn login(&self, secret: Secret) -> Login {
        Login {
            user: self.user.clone(),
            secret,
        }
    }

    /// Logs in to both servers at once, then leaves.
    pub async fn check(&self, secret: Secret, tls: &TlsConnector) -> Checked {
        let login = self.login(secret);
        let (incoming, outgoing) = tokio::join!(
            self.check_incoming(&login, tls),
            check_outgoing(&self.outgoing, &login, tls)
        );
        log::info!(
            "mail: check: incoming {}, outgoing {}",
            outcome(&incoming),
            outcome(&outgoing)
        );
        Checked { incoming, outgoing }
    }

    /// Hands one built message over; gives the server's limit.
    pub async fn send(
        &self,
        secret: Secret,
        envelope: &[String],
        message: &[u8],
        tls: &TlsConnector,
    ) -> Result<Option<u64>> {
        let mut smtp = Smtp::connect(&self.outgoing, &self.login(secret), tls).await?;
        let limit = smtp.limit();
        let sent = smtp.send(&self.address, envelope, message).await;
        // The answer is in: the logout neither waits nor counts.
        tokio::spawn(async move {
            if let Err(err) = smtp.quit().await {
                log::warn!("mail: SMTP logout after sending failed: {err}");
            }
        });
        sent.map(|()| limit)
    }

    /// Gmail, Microsoft and iCloud file sent mail themselves.
    pub fn files_sent_itself(&self) -> bool {
        let known = [
            "smtp.gmail.com",
            "smtp.office365.com",
            "smtp-mail.outlook.com",
            "smtp.mail.me.com",
        ];
        let host = &self.outgoing.host;
        self.auth != Auth::Password || known.iter().any(|it| host.eq_ignore_ascii_case(it))
    }

    async fn check_incoming(&self, login: &Login, tls: &TlsConnector) -> Result<()> {
        match self.protocol {
            Protocol::Imap => {
                Imap::connect(&self.incoming, login, tls)
                    .await?
                    .logout()
                    .await
            }
            Protocol::Pop { .. } => Pop::connect(&self.incoming, login, tls).await?.quit().await,
        }
    }
}

async fn check_outgoing(server: &Server, login: &Login, tls: &TlsConnector) -> Result<()> {
    Smtp::connect(server, login, tls).await?.quit().await
}

fn outcome(result: &Result<()>) -> String {
    match result {
        Ok(()) => "passed".into(),
        Err(err) => format!("failed ({})", logged(err)),
    }
}

/// Kind and reply code; server text may echo secrets.
pub fn logged(err: &Error) -> String {
    match err {
        Error::Rejected(text) => match reply_code(text) {
            Some(code) => format!("login refused, code {code}"),
            None => "login refused".into(),
        },
        Error::Connect(err) => format!("cannot connect, {:?}", err.kind()),
        Error::Timeout(_) | Error::Closed(_) | Error::Unsupported(_) | Error::Unavailable(_) => {
            err.to_string()
        }
        Error::Tls(_) => "TLS failed".into(),
        Error::Server(text) => match reply_code(text) {
            Some(code) => format!("server refused, code {code}"),
            None => "server refused".into(),
        },
        Error::Protocol(_) => "unreadable reply".into(),
        _ => "other failure".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_log_keeps_the_code_not_the_servers_words() {
        let echoed = Err(Error::Rejected(
            "535 5.7.3 bad user=ann auth=Bearer SECRET".into(),
        ));
        assert_eq!(outcome(&echoed), "failed (login refused, code 535)");
        let imap = Err(Error::Rejected("NO [AUTHENTICATIONFAILED] SECRET".into()));
        assert_eq!(outcome(&imap), "failed (login refused)");
        assert_eq!(
            outcome(&Err(Error::Server("SECRET".into()))),
            "failed (server refused)"
        );
        assert_eq!(
            outcome(&Err(Error::Server("501 SECRET".into()))),
            "failed (server refused, code 501)"
        );
        assert_eq!(outcome(&Ok(())), "passed");
    }
}
