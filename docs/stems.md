# Stem separation (optional)

Stem separation is not built in. Install [`demucs`](https://github.com/splitfireai/demucs-rs) and
put it on your `PATH` (or set `SPLITFIRE_DEMUCS_BIN`). SplitFire starts `demucs --mcp` the first
time a session begins, and offers `separate_stems` and `list_models` as tools. Separation runs
locally and can take minutes; the first use of a model downloads its weights, and the permission
prompt tells you how large the download is. If `demucs` is missing or fails to start, SplitFire
logs one line and carries on without it. An MCP server named `demucs` supplied by your editor
takes precedence. `SPLITFIRE_MCP_DEMUCS=off` disables it.

Apps that embed SplitFire decide what stems mean the same way. They pass a `demucs` MCP server of
their own in `session/new`, or return no built-in servers from their `Profile` and write their own
stems guidance. The SplitFire AI Audio Separator supplies its own executable in `--mcp` mode on
its on-device engine; KaroKowe Jam and KaroKowe Karaoke supply none and point users at their in-app flows. The stem
hooks only check the tool name `mcp__demucs__separate_stems` and the `list_models` and
`separate_stems` result shapes (`structuredContent.models[]{id,size_mb,cached}` and
`structuredContent.stems[].path`).

Separate only music you have the right to work with.

## Other MCP servers

Stdio MCP servers configured in your editor are connected for each session. Their tools show up
as `mcp__<server>__<tool>`, ask for permission unless the server marks them read-only, stream
progress into the tool call, and are cancelled when you cancel the turn. A server that fails to
start is skipped.
