//! Remote pictures, fetched only once the reader allows.

use std::time::{Duration, Instant};

use ureq::Agent;

use crate::{Error, Result};

/// Larger pictures are refused.
pub const LARGEST: u64 = 10 << 20;
const TIMEOUT: Duration = Duration::from_secs(20);
/// Redirects followed, as ureq's own default.
const HOPS: usize = 10;

/// A web picture's type and bytes; blocking.
pub fn picture(url: &str) -> Result<(String, Vec<u8>)> {
    web(url)?;
    let agent = crate::proxy::agent(Agent::config_builder().timeout_global(Some(TIMEOUT)))?;
    fetched(&agent, url)
}

/// As `picture`; None once `going` fails, checked before every hop.
pub fn picture_while(url: &str, going: &dyn Fn() -> bool) -> Result<Option<(String, Vec<u8>)>> {
    picture_within(url, going, TIMEOUT)
}

/// As `picture_while`, all hops within `limit`.
pub fn picture_within(
    url: &str,
    going: &dyn Fn() -> bool,
    limit: Duration,
) -> Result<Option<(String, Vec<u8>)>> {
    let builder = Agent::config_builder().timeout_global(Some(limit));
    // Redirects are followed here, so each hop can stop.
    let agent = crate::proxy::agent(builder.max_redirects(0))?;
    // One limit for the picture, every hop included.
    let deadline = Instant::now() + limit;
    let mut url = url.to_owned();
    for _ in 0..=HOPS {
        web(&url)?;
        if !going() {
            return Ok(None);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::Fetch("the picture took too long".into()));
        }
        let request = agent.get(&url).config().timeout_global(Some(left)).build();
        let response = request.call().map_err(failed)?;
        if !response.status().is_redirection() {
            return taken(response).map(Some);
        }
        let place = (response.headers().get("location"))
            .and_then(|value| value.to_str().ok())
            .and_then(|place| hop(&url, place.trim()));
        url = place.ok_or_else(|| Error::Fetch("a redirect to nowhere".into()))?;
    }
    Err(Error::Fetch("too many redirects".into()))
}

/// Only http and https are fetched.
fn web(url: &str) -> Result<()> {
    let lower = url.to_ascii_lowercase();
    match lower.starts_with("http://") || lower.starts_with("https://") {
        true => Ok(()),
        false => Err(Error::Fetch("only web pictures are fetched".into())),
    }
}

/// Where a redirect from `from` to `place` leads (RFC 3986).
pub fn hop(from: &str, place: &str) -> Option<String> {
    let from = url::Url::parse(from).ok()?;
    from.join(place).ok().map(String::from)
}

/// The picture at `url` through `agent`.
pub(crate) fn fetched(agent: &Agent, url: &str) -> Result<(String, Vec<u8>)> {
    taken(agent.get(url).call().map_err(failed)?)
}

fn failed(err: ureq::Error) -> Error {
    crate::proxy::fault(err).unwrap_or_else(|err| Error::Fetch(err.to_string()))
}

/// A picture's type and bytes, or why it is none.
fn taken(mut response: ureq::http::Response<ureq::Body>) -> Result<(String, Vec<u8>)> {
    let kind = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(|value| value.trim().to_ascii_lowercase())
        .unwrap_or_default();
    if !kind.starts_with("image/") {
        return Err(Error::Fetch(format!("{kind:?} is not a picture")));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(LARGEST)
        .read_to_vec()
        .map_err(|err| Error::Fetch(err.to_string()))?;
    Ok((kind, bytes))
}
