# Editors and terminal

## Use with Zed

Editors launch the agent with piped stdio, which selects ACP mode (or pass `--acp`).

```json
{
  "agent_servers": {
    "splitfire-agent": {
      "command": "/path/to/splitfire-agent",
      "args": ["--acp"]
    }
  }
}
```

The model picker lists the models Onde Cloud serves for your app. Editors that support boolean
config options also get an "Auto-approve actions" toggle per thread. Threads are saved to disk, so
Zed can reopen and import them after a restart; a thread whose history is gone reopens empty with
a short notice instead of failing. Linked files (`@`-mentions and selections) are inlined, only
the selected lines for a selection; links to audio files are handed to `analyze_audio` instead.
Token usage is reported against `SPLITFIRE_CONTEXT_WINDOW`.

## Use from the terminal

```sh
cd my-project
splitfire-agent            # asks before edits and commands
splitfire-agent --yolo     # approves everything
```

Enter sends, Esc cancels a running turn, Up/Down and PgUp/PgDn scroll, Ctrl-C or `/quit` exits.
Approval prompts take `y` (allow), `a` (always allow this tool), `n` (reject) or `r` (always reject this tool). The TUI is itself
an ACP client: it starts `splitfire-agent --acp` as a subprocess.
