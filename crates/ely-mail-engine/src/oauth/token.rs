use std::time::{Duration, SystemTime};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use ureq::Agent;

use super::{Provider, Tokens};
use crate::{Error, Result, Token};

const TIMEOUT: Duration = Duration::from_secs(30);

/// Microsoft's tenant for personal accounts.
const PERSONAL: &str = "9188040d-6c67-4c5b-b112-36a304b66dad";

#[derive(Deserialize)]
struct Granted {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
    id_token: Option<String>,
}

#[derive(Deserialize)]
struct Refused {
    error: String,
    error_description: Option<String>,
}

#[derive(Deserialize)]
struct Claims {
    email: Option<String>,
    preferred_username: Option<String>,
    tid: Option<String>,
}

/// Posts to the token endpoint off the async thread.
pub(super) async fn post(
    provider: &Provider,
    form: Vec<(&'static str, String)>,
    refreshing: bool,
) -> Result<Tokens> {
    let url = provider.token.clone();
    let name = provider.name;
    let started = SystemTime::now();
    let (status, body) = tokio::task::spawn_blocking(move || send(&url, &form))
        .await
        .map_err(|err| Error::Token(Token::Stopped(err.to_string())))??;
    answered(name, status, &body, started, refreshing)
}

/// The token endpoint's answer read.
pub(crate) fn answered(
    name: &str,
    status: u16,
    body: &str,
    started: SystemTime,
    refreshing: bool,
) -> Result<Tokens> {
    if status == 200 {
        let tokens = granted(body, started)?;
        log::info!(
            "oauth: {name} token granted, refresh {}",
            tokens.refresh.is_some()
        );
        return Ok(tokens);
    }
    // Asked to come back: by status, or by OAuth code.
    let busy = matches!(status, 408 | 429 | 500..=599);
    let refused: Refused = serde_json::from_str(body).map_err(|_| match busy {
        true => Error::Token(Token::Busy(status)),
        false => Error::Token(Token::Status(status)),
    })?;
    if busy
        || matches!(
            refused.error.as_str(),
            "temporarily_unavailable" | "server_error"
        )
    {
        log::warn!(
            "oauth: {name} token endpoint busy ({status}, {})",
            refused.error
        );
        return Err(Error::Token(Token::Busy(status)));
    }
    let reason = match refused.error_description {
        Some(text) => format!("{}: {text}", refused.error),
        None => refused.error.clone(),
    };
    log::warn!("oauth: {name} token refused ({status}, {})", refused.error);
    if refreshing
        && matches!(
            refused.error.as_str(),
            "invalid_grant" | "interaction_required"
        )
    {
        return Err(Error::SignInAgain(reason));
    }
    Err(Error::SignIn(reason))
}

fn send(url: &str, form: &[(&'static str, String)]) -> Result<(u16, String)> {
    let config = Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false);
    sent(&crate::proxy::agent(config)?, url, form)
}

/// The form posted through `agent`: status and body.
pub(crate) fn sent(
    agent: &Agent,
    url: &str,
    form: &[(&'static str, String)],
) -> Result<(u16, String)> {
    let mut response = agent
        .post(url)
        .send_form(form.iter().map(|(key, value)| (*key, value.as_str())))
        .map_err(|err| {
            crate::proxy::fault(err)
                .unwrap_or_else(|err| Error::Token(Token::Unreachable(err.to_string())))
        })?;
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|err| Error::Token(Token::Unreadable(err.to_string())))?;
    Ok((status, body))
}

fn granted(body: &str, started: SystemTime) -> Result<Tokens> {
    let granted: Granted = serde_json::from_str(body)
        .map_err(|err| Error::Token(Token::Unreadable(err.to_string())))?;
    let (email, personal) = match &granted.id_token {
        Some(token) => claims(token)?,
        None => (None, false),
    };
    Ok(Tokens {
        access: granted.access_token,
        expires_at: started + Duration::from_secs(granted.expires_in),
        refresh: granted.refresh_token,
        email,
        personal,
    })
}

/// The address, and whether the account is personal.
fn claims(token: &str) -> Result<(Option<String>, bool)> {
    let unreadable = || Error::Token(Token::IdToken);
    let payload = token.split('.').nth(1).ok_or_else(unreadable)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|_| unreadable())?;
    let claims: Claims = serde_json::from_slice(&bytes).map_err(|_| unreadable())?;
    let from = match (&claims.email, &claims.preferred_username) {
        (Some(_), _) => "email",
        (None, Some(_)) => "preferred_username",
        (None, None) => "no claim",
    };
    let differ = match (&claims.email, &claims.preferred_username) {
        (Some(email), Some(name)) => !email.eq_ignore_ascii_case(name),
        _ => false,
    };
    let account = match claims.tid.as_deref() {
        Some(PERSONAL) => "personal",
        Some(_) => "work or school",
        None => "no tenant",
    };
    log::info!("oauth: address from {from}, claims differ {differ}, {account} account");
    let personal = claims.tid.as_deref() == Some(PERSONAL);
    Ok((claims.email.or(claims.preferred_username), personal))
}
