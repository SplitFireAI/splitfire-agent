# Development

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

CI runs these, plus `node scripts/check-release-versions.mjs`. To catch the formatting check before you push, enable the
tracked pre-commit hook once per clone:

```sh
git config core.hooksPath .githooks
```

SplitFire is built on the Onde Agent Platform crates in the
[`onde-ed`](https://github.com/ondeinference/ed) workspace, checked out next to this repository:
`ed-acp` (the ACP server: sessions, auth, the turn loop, approval, workspace tools),
`ed-acp-tui` (the terminal UI) and `ed-mcp` (MCP over `rmcp`). This crate holds the music.

The integration tests run the real binary against a scripted mock model and a test MCP server
(`src/bin/mcp_stdio_stub.rs`, from `ed-mcp`). `tests/acp_compliance.rs` runs the platform's ACP
conformance suite from `ed-acp-testkit` plus SplitFire's own tests. `tests/live.rs` talks to Onde
Cloud and is skipped unless `ONDE_API_KEY` is set.

```
src/main.rs            flags and mode dispatch (ACP, TUI, --login, --logout, --setup, --list-models)
src/lib.rs             the library: the Profile and its public pieces, for embedding apps
src/profile.rs         the ed-acp Profile: identity, tools, commands, built-in demucs
src/onde_auth.rs       "Sign in with Onde" (loopback + PKCE), cli feature
src/onde_sign_in.rs    sign-in wiring for editors, --login and --logout, cli feature
src/prompt.rs          system prompt and slash commands
src/tools/             theory, audio analysis and separation-library tools
src/theory/            pitch, interval, scale, chord, key, tempo
src/audio/             decoding and analysis
src/embed/             glue for Tauri hosts, embed feature
registry/              ACP registry submission
packaging/             npm, PyPI, NuGet, winget and Windows packaging
scripts/               keeps the manifests at the version in Cargo.toml
```
