# Tools

## Music theory

These tools are exact and read-only, and never ask for permission.

| Tool | Does |
|------|------|
| `theory_scale` | Spell a scale or mode from any root, with intervals, key signature and the diatonic chords (C# major really has E# and B#) |
| `theory_chord` | Spell a chord symbol (`F#m7b5`, `Bb13#11/D`, `C6/9`) or identify chords from notes |
| `theory_transpose` | Transpose chords or notes by semitones or between keys, with correct enharmonic spelling |
| `theory_progression` | Roman numerals, functions, secondary dominants, borrowed chords and ranked key candidates; or realize numerals (`ii7 V7 Imaj7`) in a key |
| `theory_tempo` | Note values (straight, dotted, triplet) in ms and Hz, bar length, sample counts, bpm from a loop length |
| `theory_pitch` | Note name, MIDI number and frequency conversion, with cents offset and adjustable A4 |

## Audio analysis

`analyze_audio` reads WAV, FLAC, MP3, OGG, M4A/AAC and AIFF and reports
duration, sample rate, channels, peak, RMS, integrated loudness (LUFS), and estimated tempo
(including half and double time) and key with a confidence. Tempo and key are signal-analysis
estimates, and the agent says so. Audio attached to a prompt is saved to a scratch file and the
model is given its path.

## Project files

`read_file`, `write_file`, `edit_file`, `list_directory`, `run_command`, with
permission prompts for writes and commands, multi-root workspaces, and the client's own
`fs/*` and `terminal/*` methods when the editor offers them.

## Slash commands

`/analyze <file>`, `/chords <progression>`, `/practice <goal>`, and
`/stems <file>` when stem separation is installed.

## Sessions

Sessions persist across restarts: `session/list`, `load` (with tool calls and their output
replayed), `resume`, `close` and `delete`.
