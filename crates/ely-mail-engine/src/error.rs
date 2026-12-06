use std::{fmt, io};

pub type Result<T> = std::result::Result<T, Error>;

/// Why a mail server conversation failed; server words kept.
#[derive(Debug)]
pub enum Error {
    /// No TCP connection: name lookup, refusal, reset.
    Connect(io::Error),
    /// TLS handshake or certificate check failed.
    Tls(String),
    /// The server refused the credentials.
    Rejected(String),
    /// The server refused a command after login.
    Server(String),
    /// The server said something the client cannot read.
    Protocol(String),
    /// The server did not answer in time.
    Timeout(crate::Stage),
    /// The server or a proxy closed the connection.
    Closed(crate::Stage),
    /// The message went out; its acceptance is unknown.
    Unsure(Box<Error>),
    /// An address or login the protocol cannot carry.
    Invalid(String),
    /// Text that is not a mail address.
    NotAddress(String),
    /// A message that cannot be read or written.
    Mime(String),
    /// The local store failed: database, disk or damage.
    Store(String),
    /// An account with this address is already kept.
    Taken(String),
    /// The store refuses writes; the reason says why.
    ReadOnly(String),
    /// The system credential store failed.
    Vault(String),
    /// The credential store keeps no secret for the account.
    NoSecret,
    /// This build has no client ID for the provider.
    Unavailable(&'static str),
    /// Sign-in did not finish; the reason says why.
    SignIn(String),
    /// The provider revoked the refresh token.
    SignInAgain(String),
    /// The token request failed before the provider answered.
    Token(Token),
    /// A remote picture did not come.
    Fetch(String),
    /// The server lacks an extension the step needs.
    Unsupported(Extension),
    /// Larger than the server takes, in bytes.
    TooLarge { size: u64, limit: u64 },
    /// Deleted here; a late download is not kept.
    Deleted,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connect(err) => write!(f, "cannot connect: {err}"),
            Self::Tls(text) => write!(f, "TLS failed: {text}"),
            Self::Rejected(text) => write!(f, "login refused: {text}"),
            Self::Server(text) => write!(f, "server refused: {text}"),
            Self::Protocol(text) => write!(f, "unreadable reply: {text}"),
            Self::Timeout(step) => write!(f, "no answer while {step}"),
            Self::Closed(step) => write!(f, "the connection closed while {step}"),
            Self::Unsure(why) => write!(f, "the server may have accepted it: {why}"),
            Self::Invalid(text) => write!(f, "cannot be sent: {text}"),
            Self::NotAddress(text) => write!(f, "not a mail address: {text:?}"),
            Self::Mime(text) => write!(f, "unreadable message: {text}"),
            Self::Store(text) => write!(f, "local store failed: {text}"),
            Self::Taken(address) => write!(f, "{address} is already added"),
            Self::ReadOnly(text) => write!(f, "local store is read-only: {text}"),
            Self::Vault(text) => write!(f, "credential store failed: {text}"),
            Self::NoSecret => write!(f, "no saved password or token"),
            Self::Unavailable(name) => write!(f, "{name} sign-in is not in this build"),
            Self::SignIn(text) => write!(f, "sign-in failed: {text}"),
            Self::SignInAgain(text) => write!(f, "sign in again: {text}"),
            Self::Token(token) => write!(f, "token request failed: {token}"),
            Self::Fetch(text) => write!(f, "picture not fetched: {text}"),
            Self::Unsupported(name) => write!(f, "the server does not support {name}"),
            Self::TooLarge { size, limit } => {
                write!(f, "the message is {size} bytes; the server takes {limit}")
            }
            Self::Deleted => write!(f, "the message was deleted here"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        Self::Store(err.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::Store(format!("a stored field: {err}"))
    }
}

/// How a token request failed; details are system words.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Token {
    /// An HTTP status with an unreadable body.
    Status(u16),
    Unreachable(String),
    Unreadable(String),
    /// The request task ended early.
    Stopped(String),
    /// The ID token's claims did not parse.
    IdToken,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status(status) => write!(f, "endpoint answered {status}"),
            Self::Unreachable(text) => write!(f, "endpoint unreachable: {text}"),
            Self::Unreadable(text) => write!(f, "reply unreadable: {text}"),
            Self::Stopped(text) => write!(f, "request stopped: {text}"),
            Self::IdToken => write!(f, "ID token unreadable"),
        }
    }
}

/// A protocol extension a step needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Extension {
    EightBitMime,
    SmtpUtf8,
    StartTls,
    XOauth2,
    /// Any login method these credentials fit.
    Auth,
    UidPlus,
}

impl fmt::Display for Extension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EightBitMime => "8BITMIME",
            Self::SmtpUtf8 => "SMTPUTF8",
            Self::StartTls => "STARTTLS",
            Self::XOauth2 => "XOAUTH2",
            Self::Auth => "AUTH",
            Self::UidPlus => "UIDPLUS",
        })
    }
}

/// An outbox failure; details hold only server or system words.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reason {
    Connect(String),
    Tls(String),
    Rejected(String),
    Server(String),
    Protocol(String),
    Timeout(crate::Stage),
    Closed(crate::Stage),
    Vault(String),
    NoSecret,
    Store(String),
    SignIn(String),
    SignInAgain(String),
    Token(Token),
    TooLarge { size: u64, limit: u64 },
    Unsupported(Extension),
    NotAddress(String),
    /// This build lacks the provider's client ID.
    Unavailable(String),
    NoSentFolder,
    AccountGone,
    /// The send task broke; it may have gone.
    TaskBroke(String),
    /// ElyMail's own fault, never the server's.
    Internal(String),
    /// Words kept before reasons had kinds.
    Earlier(String),
}

impl From<&Error> for Reason {
    fn from(error: &Error) -> Self {
        match error {
            Error::Connect(err) => Self::Connect(err.to_string()),
            Error::Tls(text) => Self::Tls(text.clone()),
            Error::Rejected(text) => Self::Rejected(text.clone()),
            Error::Server(text) => Self::Server(text.clone()),
            Error::Protocol(text) => Self::Protocol(text.clone()),
            Error::Timeout(stage) => Self::Timeout(*stage),
            Error::Closed(stage) => Self::Closed(*stage),
            // The outbox state already says it may have gone.
            Error::Unsure(why) => Self::from(&**why),
            Error::Vault(text) => Self::Vault(text.clone()),
            Error::NoSecret => Self::NoSecret,
            Error::Store(text) => Self::Store(text.clone()),
            Error::SignIn(text) => Self::SignIn(text.clone()),
            Error::SignInAgain(text) => Self::SignInAgain(text.clone()),
            Error::Token(token) => Self::Token(token.clone()),
            Error::TooLarge { size, limit } => Self::TooLarge { size: *size, limit: *limit },
            Error::Unsupported(extension) => Self::Unsupported(*extension),
            Error::NotAddress(text) => Self::NotAddress(text.clone()),
            Error::Unavailable(name) => Self::Unavailable((*name).to_owned()),
            // A message ElyMail built breaks none of these.
            Error::Invalid(_) | Error::Mime(_) => Self::Internal(error.to_string()),
            // Not on the sending path.
            Error::Taken(_) | Error::ReadOnly(_) | Error::Fetch(_) | Error::Deleted => {
                Self::Internal(error.to_string())
            }
        }
    }
}
