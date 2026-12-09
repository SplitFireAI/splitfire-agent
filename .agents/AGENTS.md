# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

## Commands

CI (`.github/workflows/ci.yml`, ubuntu + macOS) runs exactly these:

```sh
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

CI also runs `node scripts/check-release-versions.mjs`.

- Single test: `cargo test --test acp_integration <name>` (or `--lib <name>` for unit tests in `src/`).
- `tests/live.rs` hits real Onde Cloud and silently skips unless `ONDE_API_KEY=app-id:app-secret` is set: `ONDE_API_KEY=... cargo test --test live -- --nocapture`.
- Enable the tracked pre-commit hook (runs `cargo fmt --check` on staged `.rs` files) once per clone: `git config core.hooksPath .githooks`.
- Run locally: `cargo run -- --login` (browser sign-in) or `--setup` (store an API key), then `cargo run` (TUI) or `cargo run -- --acp` (ACP over stdio). `SPLITFIRE_YOLO=1`/`--yolo` skips permission prompts; logs go to stderr via `RUST_LOG`.

## Architecture

This crate holds only the *music* part of the agent. The ACP server, session/turn loop, approval, workspace tools (`read_file`, `write_file`, `run_command`, ...), terminal UI and MCP layer all come from the Onde Agent Platform crates (`ed-acp`, `ed-acp-tui`, `ed-mcp`, from the `onde-ed` workspace). Look there for anything protocol- or session-related; `docs/development.md` says it is checked out next to this repo.

- `src/profile.rs`: `SplitFire` implements `ed_acp::Profile`. It is the single wiring point: identity (`INFO`, env prefix `SPLITFIRE`), system prompt, toolsets (`WorkspaceTools` + `MusicTools`), slash commands, and the lazily started built-in `demucs --mcp` server (`SharedServer`; a client-supplied MCP server named `demucs` wins). Embedding apps use that: the separator passes its own `--mcp` server, and KaroKowe Jam and KaroKowe Karaoke wrap `SplitFire` and return no built-in servers.
- `src/onde_auth.rs` and `src/onde_sign_in.rs` (`cli` feature): "Sign in with Onde", the browser sign-in (loopback + PKCE) that `SplitFire::auth` offers in the binary. `auth_for` leaves `ed-acp`'s terminal `--setup` in place when `SPLITFIRE_PROVIDER` is set in the process environment or the configured provider isn't Onde; the conformance target sets that variable. An `ONDE_API_KEY` in the environment wins over a stored sign-in, and a rejected one is an error, not a new sign-in. Embedding hosts build without `cli` and keep SplitFire's `/agent/key`.
- `src/prompt.rs`: system prompt and slash commands (`/analyze`, `/chords`, `/practice`, `/stems` only when separation is available).
- `src/tools/`: `MusicTools` is one `Toolset` exposing six `theory_*` tools, `analyze_audio` and `list_separations`. All are read-only and never prompt for approval. New tools need an entry in `definitions()`, `handles()` and `describe()`.
- `src/theory/` (pitch, interval, scale, chord, key, tempo) and `src/audio/` (symphonia decode, loudness/tempo/key analysis) are the pure computation behind the tools. The design principle is that the model calls these instead of recalling answers, so results must be exact (correct enharmonic spelling, e.g. C# major has E# and B#).
- `src/lib.rs` vs `src/main.rs`: the crate is both a library (`Profile` for hosts that embed the agent over an in-memory channel with `ed_acp::serve`) and the `splitfire-agent` binary. The `cli` feature (default) pulls in `ed-acp-tui` and the MCP test stub; build with `--no-default-features` to check the embeddable library alone.
- `src/embed/` (behind the off-by-default `embed` feature) is the SplitFire-only glue a Tauri host needs beside the published `ed-acp-tauri` crate: `embed::fetch_key` (SplitFire's `/agent/key`), `embed::splitfire_mcp` (the SplitFire API's MCP server), and `embed::trim` (drop `run_command` and swap the stems paragraph on platforms that can't start processes). It has no `tauri` dependency — the app identifier comes in as a `&str`. The `NO_STEMS_START`/`NO_STEMS_END` markers `embed::trim::replace_no_stems` keys off are defined in `src/prompt.rs`, which writes the paragraph, so the two can't drift.
- `src/embed/provider.rs`: `on_device(env)` / `use_on_device(env)` flip `SPLITFIRE_PROVIDER` in the stored `env` file for a host's settings switch (the agent re-reads that file on every `session/new`/`session/load`, so no restart). `use_on_device` drops `SPLITFIRE_MODEL` (so the per-platform local default applies) but keeps `ONDE_API_KEY`. Back to Cloud is `fetch_key` + `ed_acp_tauri::set_api_key`.
- The `local` cargo feature (off by default) enables `ed-acp/local`, i.e. `Provider::Local` on onde. It builds mistral.rs, so CI has a separate macOS `local` job (with `MISTRALRS_METAL_PRECOMPILE=0`); the main matrix stays cloud-only. `ed_acp_tauri::status()` reports `has_key: false` for the local provider, so hosts correct that themselves.
- The binary has three modes: TUI when stdin is a terminal; ACP over stdio with `--acp` or when stdin is not a terminal; plus `--login` / `--logout` / `--setup` / `--list-models`. The TUI is itself an ACP client that spawns `splitfire-agent --acp` as a subprocess.

## Tests

Integration tests run the real binary against a scripted mock model and a test MCP server (`src/bin/mcp_stdio_stub.rs`, built from `ed-mcp`'s `test-server` feature, hence it requires `cli`). `tests/acp_compliance.rs` runs the platform conformance suite from `ed-acp-testkit` plus SplitFire-specific cases; shared helpers are in `tests/common/`.

## Conventions

- Edition 2024. Per `.agents/skills/rust-coding-standard`: no `.unwrap()`/`.expect()` outside `#[cfg(test)]`, don't silently discard errors with `let _ =`.
- `packaging/registry/` holds the ACP registry submission (`agent.json`); keep its `version` in step with `Cargo.toml` when releasing.
- **Releases:** a `v*` tag starts `release-crates.yml`, which dispatches the other channels (GitHub, npm, PyPI, NuGet, then Homebrew, Scoop and winget off the GitHub release). See `.agents/skills/release`. Workflow filenames are part of each registry's trusted-publishing policy, so don't rename them. npm publishers are attached by `packaging/npm/scripts/setup-trusted-publishing.sh`; rerun it after adding a platform. Versions are copied from `Cargo.toml` by `scripts/sync-release-version.mjs`; CI runs `scripts/check-release-versions.mjs`. The `mcp-stub` feature keeps the test MCP server out of packaged builds.
- **winget:** `release-winget.yml` files the Package Request issue with `WINGET_ISSUE_TOKEN` (`public_repo`), then opens the manifest PR with `WINGET_PR_TOKEN`, a classic PAT with `public_repo`, `read:org`, `read:discussion`, and `workflow`. The first three cover forking and the `gh pr edit` GraphQL query. `workflow` is there because wingetcreate fast-forwards the token owner's fork before it branches, and GitHub refuses that sync once an upstream commit changes a file under `.github/workflows`. "The forked repository could not be synced with the upstream commits" means the PAT lacks `workflow`; add it, or sync the fork by hand and rerun.

## Remembered notes

- Maven Central `search.maven.org/solrsearch` is search-index-lagged and often returns 0 results for newly published artifacts (e.g. `com.ondeinference:onde-inference` 1.3.2 returned `numFound=0` for multiple query forms, but the artifact was live). Authoritative sources for a "is X published on Maven Central?" check, in order of truth: (1) `https://central.sonatype.com/api/internal/browse/component/versions?filter=namespace:<g>,name:<a>` — the modern API, returns `version` + `publishedEpochMillis`; (2) `https://repo1.maven.org/maven2/<group-path>/<artifact>/maven-metadata.xml` — has `<latest>`/`<release>`/`<lastUpdated>`, definitive; (3) `curl -I https://repo1.maven.org/maven2/<group-path>/<artifact>/<version>/<artifact>-<version>.pom` — confirms the POM is live. Always use `User-Agent: Mozilla/5.0` because Xcode-shipped Python 3.9's `urllib` can JSON-decode-error on some endpoints.
