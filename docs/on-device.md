# On-device inference

The agent can run its model on your own machine, offline and without a key. It is a cargo
feature because it builds mistral.rs and its model runtime, so the release binaries stay
cloud-only:

```sh
cargo install splitfire-agent --features local
SPLITFIRE_PROVIDER=local splitfire-agent        # or pick "On-device" in `splitfire-agent --setup`
```

The first turn downloads the model (about 2.5 GB for Qwen3 4B Instruct 2507, about 1 GB for
Qwen3 1.7B on phones) into the Hugging Face cache (`HF_HOME`). Only models from onde's
tool-calling catalog are accepted, since the agent depends on tool calls. The on-device model
reads text only: images and audio attachments reach it as a note naming the file, and
`analyze_audio` still works from the path. A build without the feature accepts
`SPLITFIRE_PROVIDER=local` but every turn fails saying how to enable it.
