<p align="center">
  <img src="docs/assets/logo.png" alt="SplitFire" width="96">
</p>

<h1 align="center">SplitFire AI Agent</h1>

<p align="center"><strong>Play like you mean it.</strong></p>

<p align="center">
  <a href="https://crates.io/crates/splitfire-agent"><img src="https://img.shields.io/crates/v/splitfire-agent?style=flat-square&labelColor=17211D&color=235843" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/@splitfireai/agent"><img src="https://img.shields.io/npm/v/@splitfireai/agent?style=flat-square&labelColor=17211D&color=235843" alt="npm"></a>
  <a href="https://pypi.org/project/splitfire-agent/"><img src="https://img.shields.io/pypi/v/splitfire-agent?style=flat-square&labelColor=17211D&color=235843" alt="PyPI"></a>
  <a href="https://www.nuget.org/packages/SplitFireAI.Agent"><img src="https://img.shields.io/nuget/v/SplitFireAI.Agent?style=flat-square&labelColor=17211D&color=235843" alt="NuGet"></a>
  <a href="https://github.com/SplitFireAI/splitfire-agent/releases"><img src="https://img.shields.io/github/v/release/SplitFireAI/splitfire-agent?style=flat-square&labelColor=17211D&color=235843" alt="Release"></a>
  <a href="https://github.com/SplitFireAI/splitfire-agent/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/SplitFireAI/splitfire-agent/ci.yml?style=flat-square&labelColor=17211D&color=235843&label=CI" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-235843?style=flat-square&labelColor=17211D" alt="License"></a>
</p>

A music assistant that speaks the [Agent Client Protocol](https://agentclientprotocol.com) and
ships its own terminal UI. It covers music theory, production, the music industry, culture and
live shows, and it computes note spelling, chords, keys, tempo maths and audio measurements with
tools instead of having the model recall them. It runs on
[Onde Inference](https://ondeinference.com), and is built on the official
[Rust SDK](https://github.com/agentclientprotocol/rust-sdk).

## Install

```sh
cargo install splitfire-agent   # or brew, npm, pip, dotnet, winget, scoop
splitfire-agent --setup   # store your Onde API key
```

Browser sign-in (`splitfire-agent --login`) ships with the release after 1.3.0. Binaries are on the
[releases page](https://github.com/SplitFireAI/splitfire-agent/releases). Every channel is in [docs/install.md](docs/install.md).

## Use it your way

- **In your editor.** Any ACP client starts `splitfire-agent --acp`. See [editors](docs/editors.md).
- **In the terminal.** Run `splitfire-agent` in your project. See [terminal](docs/editors.md#use-from-the-terminal).
- **On your own machine.** Build with `--features local` to run offline without a key. See [on-device inference](docs/on-device.md).
- **In your app.** The `embed` feature runs the agent in-process. See [embedding](docs/embedding.md).

## What it can do

- **Music theory:** scales, chords, transposition, progressions, tempo and pitch maths.
- **Audio analysis:** loudness, peak and RMS, plus tempo and key estimates.
- **Project files:** read, edit and run commands, with permission prompts and slash commands.
- **Stem separation (optional):** install [`demucs`](https://github.com/splitfireai/demucs-rs) and
  put it on your `PATH`. See [stems](docs/stems.md).

Separate only music you have the right to work with.

## Docs

[Install](docs/install.md), [editors](docs/editors.md), [tools](docs/tools.md),
[stems and MCP](docs/stems.md), [configuration](docs/configuration.md),
[on-device](docs/on-device.md), [embedding](docs/embedding.md),
[development](docs/development.md). The index is [docs/README.md](docs/README.md).

## Contributing

Issues and pull requests are welcome. Open pull requests against `development`; the checks to run
first are in [docs/development.md](docs/development.md).

## License

[Apache-2.0](LICENSE)

## Copyright

© 2026 [Splitfire AB](https://5mb.app) ([SplitFire AI](https://splitfire.ai)).
