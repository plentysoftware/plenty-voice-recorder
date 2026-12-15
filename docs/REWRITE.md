# Plenty Voice Recorder: the Rust rewrite's inventory

Everything 0.20.3 does (design handover 1.2.0 §10), ticked as the rewrite covers it. **E** = in the engine
(`crates/recorder`, tested), **C** = in Plenty Core (`recorder-core`, tested), **L** = in `crates/logic`, **A** = in
the app, **P** = seen working on the Pixel 9a (part B, 16 Dec: see STATUS for what and how). Nothing is ticked before it's tested. **[~]** = checked on the Pixel in part; what was and wasn't is after "P:".

## Screens

- [~] Recordings and Starred tabs (searching, empty, playing, with Name it) — A: built (grouped list, search with the matching line, player card, Name it, footer); E: search (names, descriptions, transcript lines with the line that matched), Starred, sort (S7), groups by day (S1), card lines, footer, `named` — P: list, Starred, Sort (newest, longest), search with the matching line, selecting, the player card; the footer counts all recordings
- [ ] Selecting — A: Star, Share, Delete with Undo, ⋮ (details, rename, description, trim, where it's kept, save to a folder)
- [~] New recording — A: this recording's spec, microphone, transcription, the round Record button, the first recording's question — P: this recording's format/rate/channels/mic, the first recording's question, Record
- [~] Recording (recording, paused, paused for a call, transcript on and off) — A: live waveform, marks, transcript as it comes, Discard · Pause · Save; L: the session — P: live waveform and time, Mark, Pause, Carry on, Save, Discard (with its question); paused for a call not checked
- [~] A recording (own, shared view-only, shared can-edit, server-only) — A: player with markers, speed, skip silence, description, transcript (find, fix, copy, share, save), details, fetching; E: find in the transcript with "2 of 5" (S3) — P: player with markers, speed, skip silence, Back 10 seconds, transcript, details; shared and server-only views not checked
- [~] Trim or cut (both kinds) — A: handles, Start/End here, play the part, new or replace; L: trim and cut tested; E: lines and markers moved; C: trim and cut over the sound — P: trim, cut, new copy and replace (original to the bin), transcript and markers moved
- [ ] First open — A: Plenty Core's one screen with Join, Use Plenty Connect?
- [~] Settings and every page in §7 — A: Recording, Transcription (models), Notifications, Permissions, Your data, Backups, Privacy, Make it yours' widgets; E: every key, default and rule (`quality`, `format`, `mic`, `filter`, `sort`; `location` protected; `model` this phone's own), speeds in 0.20.3's order — P: all 17 pages drew with Back; About 0.21.0 / Core 0.20.0
- [~] Recycle bin — L: the bin with 0.20.3's entries, bring back with the sound, 30 days; A: Plenty Core's screen; E: entries of kind `recording` with the sound's bin file, both ways (0.20.3's entries too) — P: the 0.20.3 entry with its sound came back; emptied
- [ ] The three widgets (each state), the tile — A: Quick record, Record (live clock, Pause, Save), Recent recordings; tile and shortcuts with 0.20.3's names
- [ ] Tablet and sideways two-pane — not yet: one column everywhere (part B to judge)

## Features

- [~] One tap to record: the app, a home-screen Quick record button, a Quick Settings tile; pause, carry on, mark, save or discard; pauses for a phone call and carries on after — C: the recording service (part 1, untested on a phone) — P: the notification's Pause, Mark, Save; Quick record widget, tile, a call not checked
- [~] Every format: M4A, WAV, FLAC, MP3, 3GP; 8 to 48 kHz; mono or stereo — E: formats, rates, what's really used, bit rates (0.20.3's tests); C: WAV, FLAC, MP3 writers; M4A and 3GP through the phone's encoder; L: the session writes each (marks, pauses, Recording N with named false, too short to save, discard) — P: M4A, WAV, FLAC, MP3, 3GP saved and decoded clean (48 kHz mono; 16 kHz for 3GP); other rates not tried
- [ ] Any microphone; noise reduction and steady volume where the phone has them — C: the shell's microphone list and effects
- [ ] Keeps recording with the screen off — C: the foreground service
- [~] Transcription on the phone, as you record or later; L: the worker on the queue, models (download with FUTO's redirect and Range, import, delete), the newer-phone check; English-39, English-74 (recommended), English-244 with one tap; import your own; on and off while recording — E: FUTO's models (sizes, SHA-256s, names), imports checked, the quick window, threads; C: the queue (0.20.3's file names), the runner, whisper.cpp through whisper-rs, speech cutting — P: English-39 downloaded (SHA-256 matches) and transcribed 24.75 s in about 3.2 s; live transcription and the other models not tried
- [~] Transcripts: tap a time to play, fix a word, delete a line, copy, share, save as .txt, timed .txt, .srt, .vtt; search finds words inside transcripts — E: all the formats (0.20.3's tests), cleaning, search — P: lines wrap, tap a time; saving, find not all tried
- [ ] Details: description, who and on what, format, sample rate, channels, bit rate, length, size, when, where (if on) — E: every detail with its limits
- [~] Play back: waveform with markers, back and forward 10 seconds, 0.75× to 2×, skip silence — L: the player in the recording's own time (tested at each speed, skip silence, seeking); A: built; C: waveform bars, our own time-stretch and skip silence, reading every format — P: 0.75x to 2x by the clock, skip silence by the clock, the place; pitch and sound by ear not heard
- [~] Trim and cut: new or replace (original to the bin); transcript and markers move with the sound — E — P: as Trim or cut above
- [ ] Never lost: full phone or closed app keeps what was recorded — E: which left-over files to recover, the recovered recording; C: WAV repaired, FLAC and MP3 readable when cut short
- [ ] Name, describe, star and search — E
- [ ] Share: another app at full quality, QR code to a device nearby, people on Plenty Connect — E: the copy's zip (no place)
- [ ] Sync with another device; sync through a folder — L: the runner's records, sound by SHA-256 (tested both ways); A: Other ways to sync; E: the records (sound by SHA-256), what's kept, the sound arriving
- [ ] Save every recording to a folder; add from one — E: names, `recordings.json`, adding by file name
- [ ] Plenty Connect: every recording saved to the household server (long ones in pieces), with transcript and markers; household, chosen people, or this phone only; the place is yours alone — L: the round (sounds, batches, merging, rekeying, the household down, fetching, leaving; tested with a fake server); E: what goes, batches, changes, answers (taken, too big, full, refused), merging, rekeying, this phone only, leaving
- [ ] Your data: export everything or what you tick, any size; Transfer between devices — L: the zip both ways at any size, folders both ways, Space used, settings file (tested); A: built; E: the zip both ways, 0.20.3's files in
- [ ] The shared look, connect and privacy pieces
- [ ] For tinkerers: settings as a readable file; What's stored — E: the settings file without `model`
- [~] The takeover of 0.20.3's files — E: the list file read as it is (sounds left in place), settings, imported models' names, the pull flag, missing sounds; L: end to end from a 0.20.3-shaped folder into Plenty Core's store (Android's settings XML, the shared bin's recordings), once, nothing old changed — P: a 0.20.3-shaped folder: recordings, marks, transcript, bin (with sound), settings; old files byte for byte; imported model names not tried
- [ ] **New:** bottom bar · name it later · Quick record · S1 · S2 · S3 · S4 · S5 · S6 · S7 — E: `named`, S1, S3, S7, S6's folder names

## Permissions

Microphone; notifications; foreground service (microphone, data sync, media processing); modify audio settings;
coarse and fine location (only when that setting is on); camera (only to scan a code); internet. Nothing else.

## Notifications

While recording (Pause or Carry on · Mark · Save); Transcribing (Stop transcribing); When a recording stops by
itself. Channel ids kept from 0.20.3.
