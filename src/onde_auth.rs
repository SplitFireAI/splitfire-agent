//! "Sign in with Onde" as an `ed-acp` [`AuthProvider`], for the `splitfire-agent` binary. Apps
//! that embed the agent get their key from SplitFire instead, so this is behind the `cli`
//! feature. Pairs with `onde_sign_in.rs`.

use std::sync::Arc;

use async_trait::async_trait;
use ed_acp::{
    AgentInfo, AuthCtx, AuthProvider, LlmConfig, Provider,
    agent_client_protocol::{
        self as acp, Client, ConnectionTo,
        schema::v1::{
            AuthMethod, AuthMethodAgent, CompleteElicitationNotification, CreateElicitationRequest,
            CreateElicitationResponse, ElicitationAction, ElicitationRequestScope,
            ElicitationUrlMode, ErrorCode, RequestId,
        },
    },
};

use crate::onde_sign_in as sign_in;

/// The id of the auth method, as the client sends it in `authenticate`.
pub const METHOD_ID: &str = "onde";

const KEY_VAR: &str = "ONDE_API_KEY";

/// The sign-in a profile offers. `None`, which leaves `ed-acp`'s terminal `--setup`, when whoever
/// started the process named a provider in the environment (`<PREFIX>_PROVIDER`), or when the
/// stored setup chose an on-device or OpenAI-compatible provider: neither needs an Onde account.
///
/// `login_command` is what to type in a terminal instead of signing in from an editor.
pub fn auth_for(info: AgentInfo, login_command: &'static str) -> Option<Arc<dyn AuthProvider>> {
    let named =
        std::env::var(info.env.var("PROVIDER")).is_ok_and(|provider| !provider.trim().is_empty());
    if named || LlmConfig::from_env(&info.env).provider != Provider::Onde {
        return None;
    }
    Some(Arc::new(OndeSignIn {
        info,
        login_command,
    }))
}

/// The provider and key from the environment and the stored `env` file, when there is a key.
pub fn stored_config(info: &AgentInfo) -> Option<LlmConfig> {
    Some(LlmConfig::from_env(&info.env)).filter(|config| config.api_key.is_some())
}

/// The same flow from a terminal, for `--login`. The URL is printed as well as opened, for
/// machines where the browser is somewhere else.
pub async fn login_from_terminal(info: AgentInfo) -> anyhow::Result<()> {
    let flow = sign_in::begin(&info).map_err(anyhow::Error::msg)?;
    let url = flow.authorize_url().to_string();
    println!("Opening your browser to sign in to Onde Inference.");
    println!("If it doesn't open, visit:\n\n  {url}\n");
    if !sign_in::open_browser(&url) {
        println!("(No browser could be launched from here.)");
    }
    println!("Waiting for you to connect an app…");
    let grant = sign_in::complete_loopback(flow, |grant| store(&info, grant))
        .await
        .map_err(anyhow::Error::msg)?;
    println!("Connected {}.", grant.describe());
    if key_in_environment() {
        println!("{KEY_VAR} is set and is used instead of this sign-in until you unset it.");
    }
    Ok(())
}

/// Remove the stored sign-in, for `--logout`.
pub fn logout_from_terminal(info: AgentInfo) -> anyhow::Result<()> {
    sign_in::forget(&info)?;
    println!("Signed out.");
    if key_in_environment() {
        println!("{KEY_VAR} is still set and will be used.");
    }
    Ok(())
}

/// A key given to this process, which wins over a stored one. Empty counts as unset, as in
/// `ed-acp`.
fn key_in_environment() -> bool {
    std::env::var(KEY_VAR).is_ok_and(|key| !key.is_empty())
}

fn store(info: &AgentInfo, grant: &sign_in::Grant) -> Result<(), String> {
    sign_in::save_grant(info, grant)
        .map_err(|error| format!("could not store the sign-in: {error}"))
}

struct OndeSignIn {
    info: AgentInfo,
    login_command: &'static str,
}

impl OndeSignIn {
    /// Clients such as Zed put their own "Sign-in did not complete:" in front of this.
    fn error(&self, reason: &str) -> acp::Error {
        let mut message = reason.to_string();
        if let Some(first) = message.get(..1) {
            message.replace_range(..1, &first.to_uppercase());
        }
        acp::Error::new(
            ErrorCode::InternalError.into(),
            format!(
                "{message}. Try again, or run `{}` in a terminal.",
                self.login_command
            ),
        )
    }
}

#[async_trait]
impl AuthProvider for OndeSignIn {
    fn method(&self) -> AuthMethod {
        AuthMethod::Agent(
            AuthMethodAgent::new(METHOD_ID, "Sign in with Onde")
                .description("Opens ondeinference.com in your browser to pick an app."),
        )
    }

    fn llm_config(&self) -> Option<LlmConfig> {
        stored_config(&self.info)
    }

    async fn authenticate(&self, ctx: AuthCtx<'_>) -> acp::Result<()> {
        // A key that works clears the gate without sending anyone to a browser.
        let working = match stored_config(&self.info) {
            Some(config) => sign_in::key_is_valid(&config).await,
            None => false,
        };
        if working {
            return Ok(());
        }
        // A new sign-in would be stored and then ignored.
        if key_in_environment() {
            return Err(acp::Error::new(
                ErrorCode::InternalError.into(),
                format!(
                    "Onde Inference did not accept {KEY_VAR}, or could not be reached. Fix the \
                     variable, or remove it to sign in through the browser."
                ),
            ));
        }
        let flow = sign_in::begin(&self.info).map_err(|reason| self.error(&reason))?;
        let outcome = if ctx.client_offers_url_elicitation() {
            through_client(self.info, ctx.connection, ctx.request_id, flow).await
        } else {
            tracing::info!("sign-in: opening {}", flow.authorize_url());
            if !sign_in::open_browser(flow.authorize_url()) {
                tracing::warn!("sign-in: no browser could be launched");
            }
            sign_in::complete_loopback(flow, |grant| store(&self.info, grant)).await
        };
        match outcome {
            Ok(grant) => {
                tracing::info!("sign-in: connected {}", grant.describe());
                Ok(())
            }
            Err(reason) => Err(self.error(&reason)),
        }
    }

    async fn logout(&self) -> anyhow::Result<()> {
        sign_in::forget(&self.info)?;
        Ok(())
    }
}

/// The sign-in with the editor showing the page, as a URL elicitation, so the user sees where
/// they are sent and the editor opens it. Declining ends the sign-in; an editor that fails the
/// request gets a browser opened from here.
async fn through_client(
    info: AgentInfo,
    connection: &ConnectionTo<Client>,
    request_id: RequestId,
    flow: sign_in::Flow,
) -> Result<sign_in::Grant, String> {
    let url = flow.authorize_url().to_string();
    let elicitation_id = sign_in::random_token()?;
    let ask = connection
        .send_request(CreateElicitationRequest::new(
            ElicitationUrlMode::new(
                ElicitationRequestScope::new(request_id),
                elicitation_id.clone(),
                url.clone(),
            ),
            format!(
                "Sign in to Onde Inference in your browser and pick an app for {}.",
                info.display_name
            ),
        ))
        .block_task();
    let signing_in = sign_in::complete_loopback(flow, move |grant| store(&info, grant));
    tokio::pin!(signing_in);

    // The page can be finished before the editor answers.
    enum First {
        Answer(acp::Result<CreateElicitationResponse>),
        SignedIn(Result<sign_in::Grant, String>),
    }
    let first = tokio::select! {
        answer = ask => First::Answer(answer),
        result = &mut signing_in => First::SignedIn(result),
    };
    let result = match first {
        First::SignedIn(result) => result,
        First::Answer(Ok(response)) => match response.action {
            ElicitationAction::Accept(_) => signing_in.await,
            _ => Err("the sign-in page was not opened".to_string()),
        },
        First::Answer(Err(error)) => {
            tracing::warn!("sign-in: the editor could not show the page ({error})");
            if !sign_in::open_browser(&url) {
                tracing::warn!("sign-in: no browser could be launched");
            }
            signing_in.await
        }
    };
    if result.is_ok() {
        connection
            .send_notification(CompleteElicitationNotification::new(elicitation_id))
            .unwrap_or_else(|error| {
                tracing::debug!("sign-in: could not tell the editor it finished ({error})")
            });
    }
    result
}
