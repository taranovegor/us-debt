use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use ureq::Agent;
use ureq::unversioned::multipart::Form;

use crate::HTTP_TIMEOUT;

const API_URL: &str = "https://api.telegram.org";

#[derive(Deserialize)]
struct Response<T> {
    result: Option<T>,
    description: Option<String>,
}

/// Client for the Telegram Bot API.
pub struct Bot {
    agent: Agent,
    base_url: String,
}

impl Bot {
    pub fn new(token: &str) -> Self {
        Self::with_api_url(API_URL, token)
    }

    pub(super) fn with_api_url(api_url: &str, token: &str) -> Self {
        let config = Agent::config_builder()
            .timeout_global(Some(HTTP_TIMEOUT))
            // Telegram explains a failure in the body of the error response.
            .http_status_as_error(false)
            .build();
        Self {
            agent: config.into(),
            base_url: format!("{api_url}/bot{token}"),
        }
    }

    /// Fails if Telegram rejects the request.
    pub(super) fn call<T: DeserializeOwned>(&self, method: &str, form: Form) -> Result<T> {
        let response: Response<T> = self
            .agent
            .post(format!("{}/{method}", self.base_url))
            .send(form)
            .with_context(|| format!("cannot call Telegram method {method}"))?
            .body_mut()
            .read_json()
            .with_context(|| format!("cannot parse the Telegram response to {method}"))?;
        match response.result {
            Some(result) => Ok(result),
            None => bail!(
                "Telegram method {method} failed: {}",
                response.description.as_deref().unwrap_or("no description")
            ),
        }
    }
}
