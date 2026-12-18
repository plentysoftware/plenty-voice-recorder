#!/usr/bin/env bash
# The Screens check's set-up on the emulator, before the app's first start: the made-up person has already answered
# "Allow screenshots in this app?" with Allow, so the pictures show the app (until it's answered, the app hides itself
# from screenshots and the pictures are black). Written only into the debug build's own folder on the test emulator
# (run-as); a release build, and any real install, still starts hidden. Kept the way Voice Recorder keeps it (its state file, with the shared settings under Prefs and True black, a new install's look), not as 0.20.3's Prefs.xml, which would count as taken over and skip first open.
# Then made-up recordings (Plenty Core 0.32.0's PLENTY_SCREENS_BEFORE): three short tones with names, a note, marks and a
# transcript line, as 0.20.3 kept them (files/recordings.json and files/recordings/), which the app takes over at its
# first start, so the list, a recording, the player and the tablet's two panes are pictured. Nothing here is anyone's
# real recording.
#   screens_seed.sh <package>
set -euo pipefail
pkg="${1:-${PLENTY_PKG:?the package of the app}}"
file=files/plenty-store/recorder-ui.json
kept='{"Prefs":{"plenty_theme_mode":3,"plenty_screenshots_asked":true,"plenty_secure_screen":false}}'
# handed over as base64 inside the command (adb exec-in's stdin didn't reach run-as on the emulator)
b64="$(printf '%s' "$kept" | base64 -w0)"
adb shell "echo $b64 | run-as $pkg sh -c 'mkdir -p ${file%/*} && base64 -d > $file'"
back="$(adb exec-out run-as "$pkg" cat "$file")"
if [ "$back" != "$kept" ]; then
  echo "screenshots not allowed: $file reads '$back'"
  exit 1
fi
echo "screenshots allowed ($file)"
# made-up recordings: a few seconds of a quiet tone each, 16 kHz mono WAV (not after Household's reinstall, where
# they come back from the household)
[ "${PLENTY_SEED_RECORDINGS:-1}" = 0 ] && exit 0
d="$(mktemp -d)"
mkdir -p "$d/recordings"
python3 - "$d" <<'PY'
import json, math, struct, sys, wave
d = sys.argv[1]
made = 1797000000000
rows = []
for i, (name, secs, note, star) in enumerate([("Shopping list ideas", 6, "Milk, bread, the good coffee", True),
                                              ("Song idea", 9, "", False), ("Meeting notes", 12, "Room 2", False)]):
    f = f"rec-{made + i * 3600000}.wav"
    with wave.open(f"{d}/recordings/{f}", "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(16000)
        w.writeframes(b"".join(struct.pack("<h", int(3000 * math.sin(2 * math.pi * 440 * n / 16000))) for n in range(16000 * secs)))
    rows.append({"name": name, "file": "", "ext": "wav", "seconds": secs, "made": made + i * 3600000,
                 "size": 44 + 32000 * secs, "starred": star, "note": note,
                 "transcript": [[0, 2500, "This is a made-up recording for the screens check."]] if i == 0 else [],
                 "markers": [2000] if i == 1 else [], "format": "wav", "rate": 16000, "channels": 1,
                 "id": f"seed-{i}", "localFile": f, "share": "private", "local": True, "rev": 0, "dirty": True,
                 "deleted": False, "hash": "", "owner": ""})
json.dump(rows, open(f"{d}/recordings.json", "w"))
PY
tar -C "$d" -cf "$d.tar" recordings.json recordings
adb push "$d.tar" /data/local/tmp/plenty-seed.tar >/dev/null
adb shell chmod 644 /data/local/tmp/plenty-seed.tar
adb shell "run-as $pkg sh -c 'mkdir -p files && cd files && tar -xf /data/local/tmp/plenty-seed.tar'"
adb shell rm -f /data/local/tmp/plenty-seed.tar
rm -rf "$d" "$d.tar"
[ "$(adb shell "run-as $pkg ls files/recordings" | grep -c '^rec-')" = 3 ] || { echo "made-up recordings: not put in"; exit 1; }
echo "made-up recordings put in"
