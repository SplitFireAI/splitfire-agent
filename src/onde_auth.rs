//! "Sign in with Onde" for the `splitfire-agent` binary: `ed-acp`'s shared [`OndeSignIn`], with
//! the one guard SplitFire adds. Apps that embed the agent get their key from SplitFire instead,
//! so this is behind the `cli` feature.

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use ed_acp::{
    AgentInfo, AuthCtx, AuthProvider, LlmConfig, OndeSignIn, Provider,
    agent_client_protocol::{
        self as acp,
        schema::v1::{AuthMethod, ErrorCode},
    },
};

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
    Some(Arc::new(KeyGuard {
        shared: shared(info, login_command),
        info,
    }))
}

fn shared(info: AgentInfo, login_command: &'static str) -> OndeSignIn {
    OndeSignIn::new(info).terminal_hint(login_command)
}

/// The provider and key from the environment and the stored `env` file, when there is a key.
pub fn stored_config(info: &AgentInfo) -> Option<LlmConfig> {
    Some(LlmConfig::from_env(&info.env)).filter(|config| config.api_key.is_some())
}

/// The same flow from a terminal, for `--login`. The URL is printed as well as opened, for
/// machines where the browser is somewhere else.
pub async fn login_from_terminal(info: AgentInfo) -> anyhow::Result<()> {
    shared(info, "splitfire-agent --login")
        .login_in_terminal()
        .await?;
    if key_in_environment() {
        println!("{KEY_VAR} is set and is used instead of this sign-in until you unset it.");
    }
    Ok(())
}

/// Remove the stored sign-in, for `--logout`.
pub async fn logout_from_terminal(info: AgentInfo) -> anyhow::Result<()> {
    shared(info, "splitfire-agent --login").logout().await?;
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

/// Whether the endpoint accepts the key. `GET /models` checks it without running a model.
async fn key_is_valid(config: &LlmConfig) -> bool {
    let Some(key) = &config.api_key else {
        return false;
    };
    match reqwest::Client::new()
        .get(format!("{}/models", config.base_url))
        .bearer_auth(key)
        .timeout(Duration::from_secs(15))
        .send()
        .await
    {
        Ok(response) => response.status().is_success(),
        Err(error) => {
            tracing::warn!("could not check the key: {}", error.without_url());
            false
        }
    }
}

/// The shared sign-in, plus a refusal to sign in while a key is set in the environment: a new
/// sign-in would be stored and then ignored, because the environment wins.
struct KeyGuard {
    shared: OndeSignIn,
    info: AgentInfo,
}

#[async_trait]
impl AuthProvider for KeyGuard {
    fn method(&self) -> AuthMethod {
        self.shared.method()
    }

    fn llm_config(&self) -> Option<LlmConfig> {
        stored_config(&self.info)
    }

    async fn authenticate(&self, ctx: AuthCtx<'_>) -> acp::Result<()> {
        if key_in_environment() {
            let working = match stored_config(&self.info) {
                Some(config) => key_is_valid(&config).await,
                None => false,
            };
            if working {
                return Ok(());
            }
            return Err(acp::Error::new(
                ErrorCode::InternalError.into(),
                format!(
                    "Onde Inference did not accept {KEY_VAR}, or could not be reached. Fix the \
                     variable, or remove it to sign in through the browser."
                ),
            ));
        }
        self.shared.authenticate(ctx).await
    }

    async fn logout(&self) -> anyhow::Result<()> {
        self.shared.logout().await
    }
}
