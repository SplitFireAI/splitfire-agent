//! SplitFire as a library: the music agent's [`Profile`](ed_acp::Profile), for hosts that
//! embed it instead of launching the `splitfire-agent` binary.
//!
//! A host serves [`SplitFire`] with `ed_acp::serve` over an in-memory channel and runs an ACP
//! client on the other end, which keeps the agent inside an app sandbox that can't spawn it as
//! a subprocess. Build with `default-features = false` to leave out the terminal UI.

mod audio;
#[cfg(feature = "embed")]
pub mod embed;
#[cfg(feature = "cli")]
mod onde_auth;
#[cfg(feature = "cli")]
mod onde_sign_in;
pub mod profile;
mod prompt;
mod theory;
mod tools;

pub use ed_acp;
#[cfg(feature = "cli")]
pub use onde_auth::{login_from_terminal, logout_from_terminal};
pub use profile::{DEMUCS, INFO, SplitFire};
