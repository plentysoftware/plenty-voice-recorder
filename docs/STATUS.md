# Plenty Voice Recorder: status

## Version

Released: **0.20.3 (beta)**, Kotlin, on `main` (VERSION_CODE 12). Being rewritten in Rust on branch `rust` as
**0.21.0** (VERSION_CODE 13; APKs 131, 132, 133), on Plenty Core's `recorder-core` (from 0.19.0).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, under way):** the outline (`docs/20261215 Plenty Voice Recorder Rust outline 1.0.0.md`, also in
  the inbox), the workspace, Build for the engine, the engine (`crates/recorder`), Plenty Core's pieces on
  `recorder-core`. Work started straight after the outline, on the family's earlier answers (Declan: keep flowing).

## Decisions made for Declan

- 15 Dec: version 0.21.0 (answer 73), VERSION_CODE 13.
- 15 Dec: **transcription with `whisper-rs`** (whisper.cpp 1.8.3): FUTO's `.bin` files load as they are; Candle
  can't read them, so a pure-Rust Whisper would break people's downloaded and imported models.
- 15 Dec: MP3 with `mp3lame-encoder` (LAME, LGPL-3.0); M4A and 3GP with Android's own encoder through the NDK;
  WAV and FLAC our own; recording and playing through AAudio; our own time-stretch and skip silence (no Media3).
- 15 Dec: the sounds stay in `files/recordings/` under their 0.20.3 names (not copied into Plenty Core's files by
  hash), and the bin's in `files/bin-audio/`.
- 15 Dec: no folders or tags (0.20.3 has none, the handover adds none); markers are 0.20.3's.
- 15 Dec: a list-file entry with no id is skipped and the rest read (0.20.3 stopped reading at it).
- 15 Dec (people may notice): **While recording can be switched off** in Notifications (answer 26), not "Always
  shown": Android still needs it, so it shows as quietly as Android allows, and its ⓘ says so.

## Held (waiting for Declan's go)

- Nothing yet.

## For the Plenty Core chat

- `recorder-core` (not merged, not released): coming in part 1.

## For the Plenty Connect chat

- Handover §12: Standard §5.3 (three notification buttons), §5.1 and the layout sheet (the round Record button,
  the bottom bar with Record as an action tab, the player card), §19.6 (Voice Recorder's exception). Nothing for
  the server.
