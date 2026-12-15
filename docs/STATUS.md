# Plenty Voice Recorder: status

## Version

Released: **0.20.3 (beta)**, Kotlin, on `main` (VERSION_CODE 12). Being rewritten in Rust on branch `rust` as
**0.21.0** (VERSION_CODE 13; APKs 131, 132, 133), on Plenty Core's `recorder-core` (from 0.19.0).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline (`docs/20261215 Plenty Voice Recorder Rust outline 1.0.0.md`, also in the
  inbox); the workspace with Plenty Core as a submodule on `recorder-core`; Build for the engine and logic; the
  engine (`crates/recorder`, 77 tests, 0.20.3's tests as vectors, a list file shaped as 0.20.3 writes it); Plenty
  Core's pieces on `recorder-core` (`plenty-audio`, `plenty-transcribe`, the shell's `audio` and `codec`, the
  sample's Voice Recorder pieces screen, Check's `native` job); `crates/logic` begun (7 tests: what's kept, the
  takeover of 0.20.3's folder end to end, the sound files' moves, the recording session in every format). Work
  started straight after the outline, on the family's earlier answers (Declan: keep flowing).
- **Part 2 needs first:** Plenty Core's screen pieces (the waveform, the player card, the action tab, Notifications
  rows, live widgets); the rest of `crates/logic` (the player with skip silence and speed, transcription's runner on
  the queue, Plenty Connect's round with audio in pieces, other-device and folder sync, Your data, Backups, the
  model downloads); `crates/app`; `android/` with 0.20.3's names; Build's APKs and a Native check.

## Decisions made for Declan

- 15 Dec: version 0.21.0 (answer 73), VERSION_CODE 13.
- 15 Dec: **transcription with `whisper-rs`** (whisper.cpp 1.8.3): FUTO's `.bin` files load as they are; Candle
  can't read them, so a pure-Rust Whisper would break people's downloaded and imported models.
- 15 Dec: MP3 with `mp3lame-encoder` (LAME, LGPL-3.0; it bundles LAME 4.0, 0.20.3 had 3.100, same settings); M4A
  and 3GP with Android's own encoder through the NDK; WAV and FLAC our own; playing through AAudio with our own
  time-stretch and skip silence (no Media3); the microphone through Android's `AudioRecord` in Plenty Core's
  recording service (AAudio's preset and session, needed for the effects and the headset, need Android 9; the
  app keeps Android 8).
- 15 Dec: settings and the recordings are kept as 0.20.3's shapes (the list-file object per recording in Plenty
  Core's store, the settings in `recorder-app.json`), so the engine's rules and 0.20.3's sync notes carry on.
- 15 Dec: the sounds stay in `files/recordings/` under their 0.20.3 names (not copied into Plenty Core's files by
  hash), and the bin's in `files/bin-audio/`.
- 15 Dec: no folders or tags (0.20.3 has none, the handover adds none); markers are 0.20.3's.
- 15 Dec: a list-file entry with no id is skipped and the rest read (0.20.3 stopped reading at it).
- 15 Dec (people may notice): **While recording can be switched off** in Notifications (answer 26), not "Always
  shown": Android still needs it, so it shows as quietly as Android allows, and its ⓘ says so.

## Held (waiting for Declan's go)

- **Transcription on the oldest 64-bit phones:** `whisper-rs` builds ggml once, so it can't pick the fastest build
  for each chip as 0.20.3 does. Suggested (to build in part 2): arm64 built for ARMv8.2 (dot product, half
  precision: as fast as today on the Pixel 9a), with a check at start that says "Transcription needs a newer phone"
  on Cortex-A53-only phones (about 2016 to 2018); their recording and playing are untouched. Built so far: the
  plain build (works everywhere, slower on new phones).

## For the Plenty Core chat

- `recorder-core` (from 0.19.0, not merged, not released): `plenty-audio`, `plenty-transcribe`, plenty-sync's
  `Response::location`, the shell's `audio` (`PlentyRecorder`) and `codec`, the sample's screen 27 (Plants has 25
  and 26), Check's `native` job. Merge `plants-core` (0.20.0) in once it's on `main`; release with Voice
  Recorder's part 3.

## For the Plenty Connect chat

- Handover §12: Standard §5.3 (three notification buttons), §5.1 and the layout sheet (the round Record button,
  the bottom bar with Record as an action tab, the player card), §19.6 (Voice Recorder's exception). Nothing for
  the server.
