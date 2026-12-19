# Plenty Voice Recorder: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-voice-recorder/releases/tag/v0.22.0 (pre-release, beta), from `main` 09a41c9, Release run 50492147626.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50493175938 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50494301416 and 50496341077 green; plentysoftware.org/apps/voice-recorder/ shows 0.22.0.
- **Old releases:** 0.20.3 deleted; 0.21.0 kept as the fallback. Tags kept.

## 0.22.0 ready (18 Dec 2026, on `rust`; the main session releases)

On **Plenty Core v0.33.0** (the submodule at the tag, b75dbcd; before it Core `main` 43bf3ad, from 0.21.0; v0.32.0 is the same code). VERSION_CODE 14 (APKs 141, 142, 143). Release note: `.github/release-note.md`. Runs: **paused 19 Dec (laptop heat) while the Core v0.33.0 commit's (e9dfc7c) Build, Screens and Household ran on GitHub; not yet seen. Next: read every PROBLEM line of any red run, fix them in one push, then release (Recipes, Voice Recorder and Budget by this helper; Calculator by its own helper).** Code on v0.33.0, version, release note and this list are done.

**Plenty Core 0.32.0's changes, done:**
- `Tapped::Move(m)` answered as the moves were before; `Tapped::Open(url)` opens Help's Plenty Software row.
- **The restore:** nothing to hand Plenty Connect. Voice Recorder's records keep their own ids (0.20.3's, not this install's prefix) and a new install pulls from the start, so your own recordings already come back after a reinstall or on a new phone, as yours (`owner_here`), their sound fetched when played; `AppInfo` already sent `group` and `install` (the same device after leaving and joining again). Household now proves it: made-up recordings go up, the app is uninstalled, installed and joined again, and walked again.
- Slint from `plenty-core/tools/slint.sh` (Build, Release, Screens, Household); `../../../slint/…` paths; licence `GPL-3.0-only`.
- From Core 0.21.0: `privacy` in `Ctx`, `export` in `settings::App`; Privacy and security is Plenty Core's own page again (the app's copy of it, without the privacy round's rows, is gone).
- **The privacy round's pieces:** Offline mode, a proxy or Tor (Orbot) for the speech models, What this app sent (`sent.json` beside the store; Clear this list), Is this app genuine? in About.
- Screens: `PLENTY_SCREENS_BEFORE=tools/screens_seed.sh` (screenshots allowed, plus three made-up recordings with a note, a mark, a star and a transcript line, as 0.20.3's files), 180 minutes; Household: the seed before the first start (its pictures show the app) and the reinstall walk; Gradle with 4 GB.

**Findings fixed** (Phone click-through 1.2.0 §21; alignment findings part 2 §3):
- UI 2 and 3: New recording's five settings sit in one line ("M4A · High · 128 kbps · 44.1 kHz · Mono · Automatic", tap to change them) so Record is the first thing to press; the "Transcribe your recordings?" question comes after the first recording is saved, not between Record and recording. The Record tab stays the recorder's screen with Back to where it came from (the handover's action tab).
- UI 4: the empty list says "Tap Record at the bottom to make one."
- Missing 5: the transcription rows name the recommended model's size ("English-74, about 80 MB"); the question already did.
- Part 2 §3.3: Your data's storage lines are plain lines (they looked tappable and did nothing). §3.4: LAME is 4.0 (mp3lame-sys 0.2.0 bundles `lame-4.0`, `LAME_MAJOR_VERSION 4`): About and the README say so (plenty-fdroid's `apps.py` still says 3.100: the main session's).
- Broken 1 (Join with the camera denied): **left for Plenty Core 0.33.0's Join Plenty Connect flow** (the brief, step 5).

**Feature parity (0.22.0)** — 0.20.3's README and screens, the handover 1.2.0, the family review answers and the Standard 3.3.0:
- [x] One tap to record from the app, the Quick record widget, the Record widget and the Quick Settings tile; pause, carry on, mark, save or discard; pauses for a call
- [x] M4A, WAV, FLAC, MP3 (LAME 4.0), 3GP; 8 to 48 kHz; mono or stereo; quality
- [x] Any microphone, Bluetooth noted; noise reduction and steady volume where the phone has them
- [x] Keeps recording with the screen off or the app swiped away (the recording service)
- [x] Transcription on the phone, as you record or later; English-39, -74 (recommended), -244 with one tap, or import your own; the newer-phone check; 32-bit phones with NEON
- [x] Transcripts: tap a time to play, fix a word, delete a line, copy, share, save as .txt, timed .txt, .srt, .vtt; search finds words inside
- [x] Details: description, who and on what, format, rate, channels, bit rate, length, size, when, where (if on)
- [x] Play back: waveform with markers, back and forward 10 seconds, 0.75× to 2× with the pitch kept, skip silence
- [x] Trim and cut, as new or replacing (the original to the bin); transcript and markers move with the sound
- [x] Never lost: a full phone or a closed app keeps what was recorded (repaired WAV, readable FLAC and MP3)
- [x] Name it later, describe, star (Starred tab) and search
- [x] Share to another app at full quality; Send to a device nearby (QR); people on Plenty Connect
- [x] Sync with another device and through a folder
- [x] Save every recording to a folder; add from one
- [x] Plenty Connect: every recording to the household server in pieces, with transcript and markers; household, chosen people or this phone only; the place yours alone; your own back after a reinstall
- [x] Your data: export everything or what you tick, Transfer between devices (all six buttons), the settings file, What's stored, Space used
- [x] Backups (the app's zip with sound, locked with the backup password), carrying the recycle bin
- [x] The recycle bin with Undo
- [x] Tablets and sideways: the list beside the open recording
- [x] Make it yours, Accessibility, Language and region, Format, Notifications (While recording can be quiet), Permissions
- [x] Privacy and security: App lock, Hide from screenshots, **Offline mode, a proxy or Tor, What this app sent (new)**; About with App and Core versions, Privacy last, **Is this app genuine? (new)**
- [x] Join Plenty Connect, one way (Plenty Core 0.33.0): Use Plenty Connect? when another Plenty app here is joined, else Scan the QR code and Paste a join link on one page, from first open and Settings; the camera asked for only on Scan
- [x] Share privately and plain file names (Plenty Core 0.33.0's `privacy_round`; for a recording's sound only the plain name: Core cleans pictures, PDFs and office files)
- [x] Lock exports and backups in the `age` format (Plenty Core 0.33.0): with the switch on, the copy and exports ask for a password and go out as `.age`
- [ ] The audio redactor (the privacy map's editor) — **needs Declan** (the privacy round plan: the editors stay with their apps' design chats; none was held for Voice Recorder)

- [x] Help and Send feedback as the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen): the app's questions from its README, then the family's; More help on the web on plentysoftware.org
- [x] Choice dialogs act on one tap (ChoiceDialog); a dialog's only text box takes the focus
- [x] Debug builds signed with one key kept in the repo (`android/app/debug.keystore`), so each installs over the last on the test phone

**Left, and why:** transcription on the oldest 64-bit phones (held for Declan since 15 Dec, built as suggested); listening by ear, recording with the screen off, through a call or on Bluetooth, and the widgets and tile (the phone round, the main session's: the microphone and home screen are off limits here); screenshots and the card for 0.22.0 (the main session's).

## Version

Released: **0.21.0 (beta), rewritten in Rust** (16 Dec 2026, `v0.21.0 at fcb83c4`), on `main` and `rust`, VERSION_CODE 13 (APKs 131, 132, 133), on **Plenty Core 0.21.0** (f316b3d, Voice Recorder's pieces released). Before it: 0.20.3 (beta), Kotlin.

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
- **Part B (16 Dec, the Pixel 9a, done; debug APK 0.21.0 from Build 49586885543):** below.
- **Laptop pass (16 Dec, after part B, done):** (1) **32-bit phones transcribe**: whisper.cpp is in the armeabi-v7a
  APK (Plenty Core `tools/android-bindgen.sh` gives bindgen the versioned target; Check's native job builds
  armeabi-v7a); a 32-bit phone with NEON can transcribe, one without is told "Transcription needs a newer phone".
  (2) **Tablets and sideways** (wider than 600 px): the list stays on the left (40%, 320 to 440 px) beside the open
  recording, kept up to date (star, name, delete); another recording opens from it; Back closes the recording.
  (3) **The old workflows check the Rust app**: Screens (Plenty Core's screens.py, six screens, built once),
  Household (plenty-connect's test server, joined by link, every screen), Device (the engine's, logic's,
  plenty-audio's and plenty-transcribe's tests run on an emulator, whisper.cpp writing down the JFK clip), Native
  (FUTO's three models checked against the app's pins and writing down the clip). (4) Transcription's page says
  plainly where to get a model when there's none ("Tap one under Models below…").
  Runs on `rust`: Native 49597818481, Device 49620812372 (76 + 26 + 29 + 6 tests and the JFK clip on the emulator),
  Screens and Household green (all six screens; Household joined "The Testers" and went through Settings joined).
  Fixed on the way: Plenty Connect's page showed `plenty_sync_settings` for the Settings row (now "Settings").
  **Not checked:** the two-pane layout by eye (the screens check has no recordings to open; tablet and sideways
  passed with the list alone) and the 32-bit APK on a phone.

### Part B: checked on the Pixel 9a (arm64 debug build, installed fresh each time)

- **Screens and Settings (1):** every screen drew (Recordings, Starred, Sort, search, selecting, New recording, the
  recording, a recording, Trim or cut, the bin) and all 17 Settings pages (Plenty Connect, Other ways to sync, Your
  data, Backups, Recycle bin, Recording, Transcription, Notifications, Permissions, Make it yours, Accessibility,
  Language and region, Format, Privacy and security, Help, Send feedback, About). Back (system and the arrow) goes
  one step everywhere, tabs included. Help opens the repo page (in Declan's GitHub app), Send feedback the mail
  chooser, Plenty Software the website. About: **App version 0.21.0, Core version 0.20.0**.
- **Live recording (2), 3 to 17 seconds each, deleted at once (the bin emptied too):** FLAC (48 kHz mono, 17.4 s, clean
  decode), M4A (AAC 128 kb/s, 3.3 s), WAV (48 kHz, 4.04 s), MP3 (128 kb/s, 4.08 s), 3GP (AMR-WB 16 kHz, 3.1 s): each
  saved, showed in the list with its length, decoded clean with ffmpeg. The live waveform draws and the time counts;
  a saved recording's waveform draws with its mark. Nothing was played back or transcribed.
- **Playback (3), test audio (a 15 s tone with two 3 s silences; 24.75 s of espeak and flite speech with two 3 s
  silences):** the sound ran for 20.02 s at 0.75x (expected 20.0), 15.05 s at 1x (15.0), 12.03 s at 1.25x (12.0),
  10.05 s at 1.5x (10.0), 7.56 s at 2x (7.5). The place on the card tracks the real time times the speed within
  about 0.3 s (1.5x: 0:01, 0:03, 0:05, 0:07, 0:09, 0:11 at +1.7, 2.9, 4.1, 5.3, 6.4, 7.7 s; 2x: 0:02 to 0:14 over
  7.7 s). Skip silence at 1x: the tone played in 9.26 s (6 s of silence skipped, 0.26 s of it kept), the place jumps
  over each silence and ends at 0:15; after 7.5 s it was at 0:13 and Back 10 seconds went to 0:03; plain Back 10
  seconds from 0:12 went to 0:02. Tapping the waveform seeks (0:07 for a tap at 7 s). **Pitch and the sound itself
  can't be heard from here: a listen by ear (pitch kept at 0.75x and 2x, skip silence not clipping words) is
  still Declan's.** The decoded output can't be captured off the phone, so it wasn't compared with the input.
- **Transcription (4), English-39 (44 MB, SHA-256 4b5480aa... matches the pinned one, downloaded in under 4 s):**
  24.75 s of speech (two sentences by espeak, one by flite, with 3 s silences) transcribed in about 3.2 s with the
  model already loaded (3 to 5 s with the first load), about 7 times faster than real time. Words: "Plenty of
  people like to record their voice." exact (twice); flite's sentence 12 of 16 words right ("Four score and ... brought
  forth" came out "For Skoram ... wrote forth"); espeak's fox sentence is mangled (the tiny model on a robot voice).
  All four formats (WAV, MP3, M4A, 3GP) and FLAC import and decode (24 s and 15 s as made).
- **Markers, trim and cut (5):** Mark at 0:07 adds a marker; cutting 5.9 to 8.9 from the 15 s tone left 12.01 s
  (WAV 1,059,326 bytes) and the markers moved (4.0 stayed, 10.0 became 7.0); cutting 2.3 to 11.4 from the speech
  took out the second transcript line and ended the first at the cut; Trim and Replace made a 5.14 s file and put the
  original in the bin with its sound. 
- **Takeover (6):** a 0.20.3-shaped folder (recordings.json with two recordings, a marker pair and a transcript; two
  WAVs; plenty_recycle_bin.json with a recording and its mp3; shared_prefs with FLAC, 48 kHz, 1.5x) placed before first
  open: two recordings with their marks, transcript and star, the bin entry (29 days left), FLAC and 48 kHz and the 1.5x
  speed kept; Bring it back returned the recording with its sound; the old files (recordings.json, the bin file,
  the sounds, the settings XML) are byte for byte the same afterwards (SHA-256). A bin entry older than 30 days is
  purged on open, as it should be. No imported model was in the test folder (the model-names takeover is covered by
  part A's tests only).
- **Notification buttons (7):** the three buttons are broadcasts to the app's own receiver, so they were sent as the
  app (`run-as ... am broadcast`) while a 3 to 27 s recording ran: Mark (the button showed Mark (1), the mark is in
  the saved file), Pause ("Paused", the time stopped at 0:13 for 3 s), Carry on, Save (saved, 27.5 s, the service and
  the microphone stopped, the notification went). Not pressed by finger in the shade: the shade wasn't opened.

### Fixed in part B (Plenty Core `recorder-core` 70044142, Check green; the app on `rust`)

1. **The microphone's sound never reached Rust: every recording was empty** (`UnsatisfiedLinkError` on
   `PlentyRecorder.pcm`: NativeActivity's load of the library isn't seen by the class loader). Plenty Core:
   `PlentyRecorder` loads the library (`PlentyRust.load`) in `startMic` and `onStartCommand`. Affects all ABIs.
2. **Play did nothing after a speed change at the end of a recording** (the player was "at the end but not ended").
   Play at the end (or within 0.1 s of it) now starts from the start.
3. **The list's player card froze** (place and button never moved while playing): its Play didn't show playing, so the
   250 ms tick never started.
4. **A long transcript line ran off the screen and over the times** (it didn't wrap): wraps now.
5. **Saving from the notification (or a widget) left the recording screen showing a recording**: it now goes back to
   the list when the recording has ended.
6. **Trim or cut: a tap on the waveform grabbed the nearest handle**, so "Tap the waveform to move where it plays from,
   then Start here / End here" couldn't work, and the playhead wasn't drawn. A press at a handle (28 px) still takes
   it; anywhere else seeks, and the playhead is drawn (Plenty Core `Waveform`).
7. **Transcript lines ended at whisper's 30 s window** (8.05 s to 38.05 s in a 24 s recording): a line now ends with
   its piece (Plenty Core `plenty-transcribe`).

### Not checked, and why

- **Recording with the screen off, with a call, with the app swiped away, or on Bluetooth:** the microphone is private,
  the screen mustn't be turned off, and no call can be made or received from here. Part A's tests and the foreground
  service type are all there is. Still Declan's.
- **Live transcription while recording** (private; also needs a speech model), recording at 16 and 44.1 kHz and stereo
  (48 kHz mono only), the other two models (English-74 and -244; only English-39 was tried), the ARMv8.2 build on an
  older phone (the Pixel 9a has the instructions, so the plain/old-phone path can't be reached).
- **The three widgets and the Quick Settings tile** (not on the list, and they need the home screen and Quick Settings,
  which mustn't be touched), Plenty Connect, other-device and folder sync, backups, export and import (no server or
  second device).
- **Listening** (speed with the pitch kept, skip silence by ear, sound quality of MP3/M4A) is Declan's by ear.

### Things the next helpers should know

- The 32-bit APK transcribes now (laptop pass) but was never installed (the Pixel is 64-bit): Declan's, on an old
  32-bit phone if one is at hand.
- For the tablet layout: a `Text` with `wrap` directly inside a `Rectangle` doesn't get the Rectangle's width (it
  ran off the screen in the transcript); put it in a layout. `Lines` in `recorder.slint` is the fixed example. The
  list footer counts all recordings even on Starred or in a search ("2 recordings" with one shown): 0.20.3's rule,
  left as is. The waveform's spoken place ("At 0:15 of 0:15") does update while playing when a screen reader
  (TalkBack, Voice Access, Switch Access) is on: Slint sends accessibility changes only while Android says a service
  is on, and uiautomator alone doesn't count, so a dump shows the place from when it was last asked. Nothing to fix;
  check it with TalkBack on.
- Old workflows: moved to the Rust app (laptop pass). Household checks the debug build only (no R8 in a Rust app).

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

- 16 Dec (part B, people may notice): **Trim or cut's waveform: a tap seeks, a press at a handle drags it** (the
  handover's hint said so; before, any tap moved a handle). **A transcript line starts at its piece's start** (0.20.3's
  rule: up to about 2 s before the first word after a long pause; the first line is right) and ends with it.
- 16 Dec (part B): the **footer count stays 0.20.3's** (all recordings, also on Starred).
- 16 Dec (laptop pass, people may notice): **tablets and sideways show the list beside the open recording**; with
  nothing open the list takes the whole width (no empty right half). 32-bit phones transcribe again (0.20.3 did),
  only with NEON (every Android 8 32-bit phone we know of has it).
- 16 Dec (laptop pass): the **player's spoken place** is left as it is (see above: it updates for screen readers).
- 16 Dec: the old Kotlin app/ removed (Declan); main gets it at the next release, when Build checks it. The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with it (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** A backup zip adds `bin.json` (the bin's entries as 0.20.3 wrote them) and the bin's sounds as `bin/<file>`, which older builds pass over; bringing a backup in puts each entry back in the bin with its sound and deletion time (not ones here already, nor ones 30 days old), and never revives a recording waiting in this phone's bin. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (waiting for Declan's go)

- **Transcription on the oldest 64-bit phones:** built as suggested: arm64's whisper.cpp for ARMv8.2 (dot product,
  half precision), and phones with only Cortex-A53 cores (no `asimddp`/`asimdhp` in `/proc/cpuinfo`) say
  "Transcription needs a newer phone" (Settings › Transcription, New recording, Transcribe); recording and playing
  are untouched. The emulator gets the plain build. Go, or keep the plain build everywhere.
  (Laptop pass, 16 Dec: still held for Declan; nothing more to build, it's already the suggestion.)
- ~~Transcription on 32-bit phones~~: **done** in the laptop pass (as suggested, in Plenty Core).

## For the Plenty Core chat

- `recorder-core` (merged and released as Plenty Core 0.21.0): part 1's sound pieces and part A's screen pieces (UI-CHANGES.md);
  0.20.0 (Plants) merged in; sample screens 25–26 Plants, 27 Voice Recorder (Camera takes the next free). Released
  with Voice Recorder as Plenty Core 0.21.0, after part B.
- **Part B (16 Dec): `recorder-core` is now at 7004414 (Check green)**, three commits on 3f2ea36: `PlentyRecorder` loads the
  app's Rust library before the microphone starts (951c853: without it no sound reached Rust, in any app that uses the
  recorder service); `Waveform` in handles mode seeks on a tap away from a handle and draws the playhead; and
  `plenty-transcribe`'s lines end with their piece. Part B is done; merged and released as Plenty Core 0.21.0.
- **Laptop pass (16 Dec): `recorder-core` is now at b3ee47f (Check green, 49595149410)**: `tools/android-bindgen.sh`
  (whisper.cpp for 32-bit ARM: bindgen given `armv7a-linux-androideabi26`), Check's native job builds armeabi-v7a.
  Any app with whisper.cpp (or another bindgen crate) on 32-bit ARM runs its `cargo ndk` through it.

## For the Plenty Connect chat

- Handover §12: Standard §5.3 (three notification buttons), §5.1 and the layout sheet (the round Record button, the
  bottom bar with Record as an action tab, the player card), §19.6 (Voice Recorder's exception). Nothing for the server.

## Screens pictures (17 Dec 2026)

- Screens screenshots were black (the app hides itself from screenshots until "Allow screenshots?" is answered, and the check never answered it). Fixed on `rust` 7256271: `tools/screens_seed.sh` writes `files/plenty-store/recorder-ui.json` with screenshots allowed (and True black, a new install's look) before the first start, on the emulator's debug build only (run-as), so first open is still a new person's; a broken seed fails the check. Screens 49881371294 green; the pictures on ci-results `screens-rust*` show the app. Release builds still start hidden.
