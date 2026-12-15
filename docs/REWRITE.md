# Plenty Voice Recorder: the Rust rewrite's inventory

Everything 0.20.3 does (design handover 1.2.0 §10), ticked as the rewrite covers it. **E** = in the engine
(`crates/recorder`, tested), **C** = in Plenty Core (`recorder-core`, tested), **L** = in `crates/logic`, **A** = in
the app, **P** = seen working on the Pixel 9a. Nothing is ticked before it's tested.

## Screens

- [ ] Recordings and Starred tabs (searching, empty, playing, with Name it) — E: search (names, descriptions, transcript lines with the line that matched), Starred, sort (S7), groups by day (S1), card lines, footer, `named`
- [ ] Selecting
- [ ] New recording
- [ ] Recording (recording, paused, paused for a call, transcript on and off)
- [ ] A recording (own, shared view-only, shared can-edit, server-only) — E: find in the transcript with "2 of 5" (S3)
- [ ] Trim or cut (both kinds) — E: lines and markers moved; C: trim and cut over the sound
- [ ] First open
- [ ] Settings and every page in §7 — E: every key, default and rule (`quality`, `format`, `mic`, `filter`, `sort`; `location` protected; `model` this phone's own), speeds in 0.20.3's order
- [ ] Recycle bin — E: entries of kind `recording` with the sound's bin file, both ways (0.20.3's entries too)
- [ ] The three widgets (each state), the tile
- [ ] Tablet and sideways two-pane

## Features

- [ ] One tap to record: the app, a home-screen Quick record button, a Quick Settings tile; pause, carry on, mark, save or discard; pauses for a phone call and carries on after — C: the recording service (part 1, untested on a phone)
- [ ] Every format: M4A, WAV, FLAC, MP3, 3GP; 8 to 48 kHz; mono or stereo — E: formats, rates, what's really used, bit rates (0.20.3's tests); C: WAV, FLAC, MP3 writers; M4A and 3GP through the phone's encoder; L: the session writes each (marks, pauses, Recording N with named false, too short to save, discard)
- [ ] Any microphone; noise reduction and steady volume where the phone has them — C: the shell's microphone list and effects
- [ ] Keeps recording with the screen off — C: the foreground service
- [ ] Transcription on the phone, as you record or later; English-39, English-74 (recommended), English-244 with one tap; import your own; on and off while recording — E: FUTO's models (sizes, SHA-256s, names), imports checked, the quick window, threads; C: the queue (0.20.3's file names), the runner, whisper.cpp through whisper-rs, speech cutting
- [ ] Transcripts: tap a time to play, fix a word, delete a line, copy, share, save as .txt, timed .txt, .srt, .vtt; search finds words inside transcripts — E: all the formats (0.20.3's tests), cleaning, search
- [ ] Details: description, who and on what, format, sample rate, channels, bit rate, length, size, when, where (if on) — E: every detail with its limits
- [ ] Play back: waveform with markers, back and forward 10 seconds, 0.75× to 2×, skip silence — C: waveform bars, our own time-stretch and skip silence, reading every format
- [ ] Trim and cut: new or replace (original to the bin); transcript and markers move with the sound — E
- [ ] Never lost: full phone or closed app keeps what was recorded — E: which left-over files to recover, the recovered recording; C: WAV repaired, FLAC and MP3 readable when cut short
- [ ] Name, describe, star and search — E
- [ ] Share: another app at full quality, QR code to a device nearby, people on Plenty Connect — E: the copy's zip (no place)
- [ ] Sync with another device; sync through a folder — E: the records (sound by SHA-256), what's kept, the sound arriving
- [ ] Save every recording to a folder; add from one — E: names, `recordings.json`, adding by file name
- [ ] Plenty Connect: every recording saved to the household server (long ones in pieces), with transcript and markers; household, chosen people, or this phone only; the place is yours alone — E: what goes, batches, changes, answers (taken, too big, full, refused), merging, rekeying, this phone only, leaving
- [ ] Your data: export everything or what you tick, any size; Transfer between devices — E: the zip both ways, 0.20.3's files in
- [ ] The shared look, connect and privacy pieces
- [ ] For tinkerers: settings as a readable file; What's stored — E: the settings file without `model`
- [ ] The takeover of 0.20.3's files — E: the list file read as it is (sounds left in place), settings, imported models' names, the pull flag, missing sounds; L: end to end from a 0.20.3-shaped folder into Plenty Core's store (Android's settings XML, the shared bin's recordings), once, nothing old changed
- [ ] **New:** bottom bar · name it later · Quick record · S1 · S2 · S3 · S4 · S5 · S6 · S7 — E: `named`, S1, S3, S7, S6's folder names

## Permissions

Microphone; notifications; foreground service (microphone, data sync, media processing); modify audio settings;
coarse and fine location (only when that setting is on); camera (only to scan a code); internet. Nothing else.

## Notifications

While recording (Pause or Carry on · Mark · Save); Transcribing (Stop transcribing); When a recording stops by
itself. Channel ids kept from 0.20.3.
