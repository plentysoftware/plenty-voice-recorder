# Plenty Voice Recorder: status

## Version

Released: **0.20.3 (beta)**, Kotlin, on `main` (VERSION_CODE 12). Being rewritten in Rust on branch `rust` as
**0.21.0** (VERSION_CODE 13; APKs 131, 132, 133), on Plenty Core's `recorder-core` (0.20.0 merged in).

## The Rust rewrite (branch `rust`)

- **Part 1 (15 Dec, done):** the outline, the workspace, the engine (`crates/recorder`, 0.20.3's tests as vectors),
  Plenty Core's sound pieces (`plenty-audio`, `plenty-transcribe`, the shell's `audio` and `codec`), `crates/logic` begun.
- **Part A (15 Dec, done):** Plenty Core's screen pieces on `recorder-core` (`Waveform`, `PlayerCard`, `RoundButton`,
  the bottom bar's action tab with words and a hold, `Message`'s button word, eight icons, the widgets' live clock,
  `files::open_write`; the sample's screen 27); `crates/logic` finished (the bin, the changes with Undo, trim and cut,
  recovery, the player with skip silence and our WSOLA, transcription's worker, the models with FUTO's redirect and
  Range, Plenty Connect's round with the sound in pieces, other-device and folder sync, Your data, the backup);
  `crates/app` (every screen of the handover, Settings' own pages, the three widgets, the tile, the shortcuts);
  `android/` with 0.20.3's names; Build (three debug APKs, whisper.cpp and LAME built on GitHub) and Release.
- **Part B (the Pixel) checks first:** speed with the pitch kept (0.75×, 1.25×, 1.5×, 2×) and skip silence by ear;
  transcription speed with English-39 and English-74 (ARMv8.2 build); recording with the screen off for five minutes,
  a call, the app swiped away; every format at 16 and 44.1 kHz; the takeover over a 0.20.3 folder; the widgets.

## Decisions made for Declan

- 15 Dec: version 0.21.0 (answer 73), VERSION_CODE 13. `whisper-rs` (whisper.cpp 1.8.3: FUTO's `.bin` load as
  they are); MP3 with LAME through `mp3lame-encoder`; M4A and 3GP through Android's encoder; playing through AAudio
  with our own time-stretch and skip silence (no Media3); the microphone through `AudioRecord` (Android 8).
- 15 Dec: kept as 0.20.3's shapes (the list file's objects in Plenty Core's store, `recorder-app.json`); the sounds
  stay in `files/recordings/`, the bin's in `files/bin-audio/` with 0.20.3's bin entries (`recorder-bin.json`).
- 15 Dec (people may notice): **While recording can be switched off** in Notifications (answer 26): Android still
  needs it, so it shows as quietly as Android allows.
- 15 Dec (part A): the widgets' Quick record button **opens the app recording** (the recording screen shows) rather
  than recording behind the home screen: Android lets a microphone service start reliably only from the app in
  front. The Record widget's Pause and Save work without opening the app. The widget's time counts by itself.
- 15 Dec (part A): the first recording's question ("Transcribe your recordings?") comes on New recording; Quick
  record never asks (it records without transcription until transcription is set up), as the handover says.
- 15 Dec (part A): Send to a device nearby and Transfer between devices send the app's zip over the Wi-Fi from
  memory, up to 1 GB of recordings; a bigger library uses Save recordings to a folder or Plenty Connect.
- 15 Dec (part A): backups are the app's zip (with the sound) written whole, then locked with the backup password as
  it's copied into the backup folder; the copy on Plenty Connect isn't offered (with sound it's rarely under 8 MB).

## Held (waiting for Declan's go)

- **Transcription on the oldest 64-bit phones:** built as suggested: arm64's whisper.cpp for ARMv8.2 (dot product,
  half precision), and phones with only Cortex-A53 cores (no `asimddp`/`asimdhp` in `/proc/cpuinfo`) say
  "Transcription needs a newer phone" (Settings › Transcription, New recording, Transcribe); recording and playing
  are untouched. The emulator gets the plain build. Go, or keep the plain build everywhere.
- **Transcription on 32-bit phones (new, part A):** whisper-rs's bindings can't be made for 32-bit ARM under
  cargo-ndk yet (bindgen asks the NDK for an unversioned target and falls back to 64-bit bindings), so the 32-bit APK
  has no whisper.cpp and says "Transcription needs a newer phone"; 0.20.3 transcribed there. Suggested: fix it in
  Plenty Core's `plenty-transcribe` (bindings made with the versioned target, `armv7a-linux-androideabi26`) before
  the release, checked by Check's native job for armeabi-v7a.

## For the Plenty Core chat

- `recorder-core` (not merged, not released): part 1's sound pieces and part A's screen pieces (UI-CHANGES.md);
  0.20.0 (Plants) merged in; sample screens 25–26 Plants, 27 Voice Recorder (Camera takes the next free). Release
  with Voice Recorder after part B.

## For the Plenty Connect chat

- Handover §12: Standard §5.3 (three notification buttons), §5.1 and the layout sheet (the round Record button, the
  bottom bar with Record as an action tab, the player card), §19.6 (Voice Recorder's exception). Nothing for the server.
