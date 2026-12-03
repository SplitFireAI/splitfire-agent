# Configuration

| Env var | Default | |
|---------|---------|---|
| `ONDE_API_KEY` | from the config `env` file | `app-id:app-secret`; wins over a sign-in |
| `SPLITFIRE_BASE_URL` | `https://cloud.ondeinference.com/v1` | override the OpenAI-compatible endpoint |
| `SPLITFIRE_PROVIDER` | `onde` | `onde`, `openai` or `local` (on-device; needs `--features local`) |
| `SPLITFIRE_MODEL` | `onde-kkk` (on-device: Qwen3 4B Instruct 2507, Qwen3 1.7B on iOS/Android) | default model |
| `SPLITFIRE_MODELS` | listed from `/models` | comma-separated list for the model picker |
| `SPLITFIRE_YOLO` | unset | `1` skips permission prompts (the default for each thread's auto-approve toggle) |
| `SPLITFIRE_CONTEXT_WINDOW` | `128000` | context size reported in `usage_update` |
| `SPLITFIRE_STEMS_DIR` | the app's iCloud and local folders | where `list_separations` looks for separated songs |
| `SPLITFIRE_DATA_DIR` | platform config dir | where `env`, sessions and scratch audio live |
| `SPLITFIRE_SURFACE` | `acp` | `tui` when launched by the terminal UI; used in the commit trailer |
| `SPLITFIRE_DEMUCS_BIN` | `demucs` on `PATH` | stem separation binary |
| `SPLITFIRE_MCP_DEMUCS` | on | `off` disables stem separation |
| `RUST_LOG` | unset | logs go to stderr |

`splitfire-agent --list-models` prints the models your endpoint serves.
