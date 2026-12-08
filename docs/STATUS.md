# Plenty Voice Recorder: status

## Version

0.20.3 (beta), December 2026. Shared code: plenty-apps a1d4cc4.

## Held for the Plenty Connect chat

- Shared sealing reads a whole export into memory below `PlentyFiles.BIG` (64 MB). A 43 MB locked export ran the phone out of memory in the release build. Asked: lower `BIG` to about 8 MB so `lockTo` streams anything bigger. The app now squeezes WAV harder as a stopgap.

## What it does now

One-tap recording (app, home-screen shortcut, quick settings tile) in M4A, WAV, FLAC, MP3 or 3GP; markers, trim, merge; transcription on the phone (whisper.cpp); Plenty Connect and phone-to-phone sync.

## In 0.20.1

- The Plenty Connect page names a recording the server didn't keep for any reason, and how many more.
- `model` (the transcription model file on this phone) is `phoneOnly`.
- Shared code 807f0c0; Screens on the shared workflow with all six variants (dim dark added); Screens and Household run on p3-* branches.

## Held (waiting for Declan's go)

- Nothing.

## Known issues

- The Device workflow (formats, trim, transcription) only runs on main, `v*` and `checks-*`: it runs when 0.20.1 reaches main.

## Click-test first

- Home-screen Record shortcut.
- A recording with a transcript syncs to the server.

## For the Plenty Connect chat

- New screenshots for the website.
