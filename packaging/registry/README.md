# ACP Registry submission

Everything needed to list splitfire-agent in the [ACP registry](https://agentclientprotocol.com/get-started/registry)
([agentclientprotocol/registry](https://github.com/agentclientprotocol/registry)).

## What the registry checks

- `initialize` advertises an agent auth method (`onde`, the browser sign-in). With a provider named
  in the environment, or a stored `openai` or `local` setup, it advertises `terminal-setup` (runs
  `--setup`) to clients that can run it.
- `session/new` and `session/prompt` return `AUTH_REQUIRED` when no Onde API key is configured.
- `icon.svg` is 16x16 and uses only `currentColor`. The source is `assets/icon.svg`: the two
  slanted bars of the splitfire.ai mark, redrawn on the pixel grid.
- The archives in `agent.json` exist. Their names carry no version, so the registry's updater
  can follow `v*` releases without a manual change.

## First submission

1. Release a version (see `.agents/skills/release`) and wait for `CLI Release GitHub` to attach the
   five archives. `agent.json` here must be at that version (`scripts/sync-release-version.mjs`).
2. Fork the registry repo and branch from its `main`:

   ```sh
   mkdir splitfire-agent
   cp packaging/registry/agent.json splitfire-agent/agent.json
   cp assets/icon.svg splitfire-agent/icon.svg     # the icon must sit next to agent.json
   uv run --with jsonschema .github/workflows/build_registry.py
   ```

   The script probes the archive URLs. Set `SKIP_URL_VALIDATION=1` only before the release exists.
3. Add a `sha256` for each archive in the registry copy, taken from the release's `checksums.txt`.
   Keep them out of `agent.json` here: they change with every release, and the registry's updater
   rewrites them.
4. Open the pull request. Registry CI validates the schema and icon, and starts the binary with an
   empty sandbox `HOME` to check for a valid `authMethods` response.

## Later releases

The registry's updater opens the version bump itself. Only change the registry copy by hand when
`agent.json` changes shape (description, platforms, arguments) or the icon changes.
