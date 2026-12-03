# Install and set up

## Install

```sh
cargo install splitfire-agent
```

Binaries for macOS and Linux (arm64 and x64) and Windows (x64) are on the
[releases page](https://github.com/SplitFireAI/splitfire-agent/releases). To build from source:

```sh
cargo build --release   # -> target/release/splitfire-agent
```

## Sign in

Browser sign-in (`--login`) ships with the release after 1.3.0. Until then, build from source to
use it, or run `--setup`.

```sh
splitfire-agent --login
```

`--login` opens ondeinference.com in your browser, where an org owner or admin picks an app. The
agent receives that app's key and stores it with the model to use (`onde-kkk` when the app allows
it). `--logout` removes it. Editors offer the same flow as **Sign in with Onde**, so nobody has to
paste a key.

To store a key by hand, or to use another provider, run `splitfire-agent --setup`. It asks for your
Onde credentials (`app-id:app-secret`, from
[ondeinference.com](https://ondeinference.com/root/login): register an app and assign a model),
checks them against Onde Cloud, and stores them in the platform config directory
(`~/Library/Application Support/splitfire-agent/env` on macOS, `~/.config/splitfire-agent/env` on
Linux, `%APPDATA%\splitfire-agent\env` on Windows). A sign-in is stored in the same file.
`ONDE_API_KEY` in the environment wins over both. If Onde Cloud rejects that key, or can't be
reached to check it, signing in fails with a message instead of opening a browser.

Editors are offered the browser sign-in. When `SPLITFIRE_PROVIDER` is set in the agent's
environment, or `--setup` chose the `openai` or `local` provider, they are offered terminal auth
(`--setup`) instead, and only if they can run it (`clientCapabilities.auth.terminal`). Restart the
agent after changing providers. Until a key exists the agent answers `session/new`,
`session/load`, `session/resume` and `session/prompt` with `AUTH_REQUIRED`. A stored key is picked
up without a restart. `logout` removes it (a key exported as `ONDE_API_KEY` stays in effect).
