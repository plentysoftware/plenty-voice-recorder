20261214 · Plenty Voice Recorder design handover · 1.2.0

# Plenty Voice Recorder: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Voice Recorder again in Rust on Plenty Core. **From:** the Plenty Voice Recorder design chat, 14 December 2026, after reading the repo (`main` at 0.20.3, and the screenshots on `ci-results` in `screens-p3-voice-recorder-0203/`), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0, Plenty Core's `plenty-ui` (its Settings page, icons and words), the app's rewrite handover 1.1.0 and its card. **Replaces:** `20261212 Plenty Voice Recorder rewrite handover 1.1.0.md` and this handover's 1.0.0 and 1.1.0 (same day; never given to Claude Code); move them all to `9-Old/`. **New since 1.0.0:** a bottom bar (Recordings · Record · Starred) with Record inside it, name it later, Quick record, and three widgets.

Plenty Calculator was the first app on Plenty Core and set the pattern. Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. The new pieces (S1 to S7)
7. Settings
8. Recording, playing and transcription: rules the engine must keep
9. Data: what's kept, the takeover, import, export and sync
10. Inventory: the definition of done
11. Crates and the shell
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates (§11), how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin is a guide to what the app does. Don't copy it, or any other project's code. Today's own FLAC writer (`FlacWriter.kt`) and speech cutter (`Speech.kt`) are ours, so they can be rewritten in Rust from the same ideas; whisper.cpp, LAME and Media3 are other people's and are never copied in.
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Voice-Recorder/Designs/` (list in §16), drawn in the true black theme, the default, with Plenty Core's own Settings icons. Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots are on `ci-results` in `screens-p3-voice-recorder-0203/shots/`.

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **Seven suggestions go into the rewrite release itself** (§6): S1 group the list by day, S2 widgets (Quick record, Record, Recent recordings), S3 find in a transcript, S4 "device" instead of "phone" in pairing and sending, S5 the Record button shows the time while recording, S6 save chosen recordings to a folder, S7 sort the list | Declan's call. The same exception to Standard §19.6 as Calculator, Warranty and Weather: build and check everything today's app does first, then add these before release. The release note says both. |
| **The New recording screen keeps its big round Record button** | An agreed exception to "a form's main button is full width", like Talk's round End call. It's what people look for in a recorder. |
| **The recording notification keeps three buttons:** Pause (or Carry on), Mark, Save | Nothing is lost in a rewrite. The Standard says one or two; it gets a note (§12). |
| **A bottom bar: Recordings · Record · Starred** | Declan's call. Record is the middle tab, **inside the bar, level with the other two**: its icon sits in a filled accent pill instead of the usual light pill, with the word "Record" under it like any tab. It never sticks out above the bar (Declan). Tap for New recording, hold for Quick record. Starred moves from a chip to a tab; the chips go. This changes the layout sheet and the Standard, which list Voice Recorder as having no bottom bar (§12). |
| **Record now, name it later** | Recording never waits for a name. The name box is optional; a recording keeps its automatic name ("Recording 4") until it's named, and shows **Name it** in the list until then (§6.8). |
| **Quick record** | One tap starts recording straight away with the Recording settings, no screen first and no name: hold the Record tab, the Quick record widget, the home-screen shortcut and the Quick Settings tile (§6.9). |
| **Widgets:** Quick record (1 × 1), Record (3 × 1, shows the time while recording), Recent recordings (4 × 2 and bigger) | Declan's call (§6.2). |
| **The outline go covers the crates** in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| Approved earlier and still standing (rewrite handover 1.1.0, past chats) | Transcription on the phone only, models from FUTO over https, no model in the app; the first recording asks about transcription; location off by default and never in anything shared; defaults M4A, 44.1 kHz, mono; transcription uses an existing Rust Whisper crate (try `whisper-rs` first, compare a pure-Rust one); encoding with Rust crates where they exist, otherwise the phone's own encoders through the shell. |

## 3. The app: what stays the same

- **Name:** Plenty Voice Recorder · home screen "Voice Recorder" · Quick Settings tile "Quick record"
- **App ID:** `org.plentysoftware.recorder` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place. The package stays `org.plentysoftware.recorder` (not voice-recorder).
- **Colours:** app #8C1D2C · accent #FF5A4E. Text on the accent is dark (the shared code picks it). **Icon:** `Designs/Plenty Voice Recorder.svg`, unchanged (a cream microphone between sound bars, with a red dot, on the app colour); keep the themed one-colour icon.
- **Version:** next after 0.20.3. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up (today 12).
- **Plenty Connect:** yes. Syncs recordings (with their audio), transcripts and markers, in the collection `recordings`. Other ways to sync: phone to phone and folder.
- **Internet:** the person's own Plenty Connect server, and FUTO's model downloads (`https://keyboard.futo.org/…`) only when the person taps one. Nothing else.
- **Launcher shortcut, pinned shortcut and tile:** keep their ids and the Android component names so pinned ones keep working (§9).

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Main screen foot | A strip in the app colour with curved top corners holds the player and a **white** Record button, with no tabs | **A real bottom bar** (Declan): app colour, curved top corners, three tabs with icons and labels, **Recordings · Record · Starred**; the tab you're on has the filled pill. **Record** is the middle tab, inside the bar and level with the others: a filled accent pill (72 × 40) with the microphone, "Record" under it. It's the screen's main action, in the accent, not white, and it never sticks out above the bar. The player becomes a **card on the plain background** just above the bar (name, "12:04 of 42:18", a thin progress line, Back 10 seconds, Play or Pause in the accent, speed). The list never hides under either (`padForBottomBar`'s Core twin). |
| 2 | Filter chips | All and Starred chips in the top bar, the chosen one filled in the accent | **Gone:** Starred is a tab. The main screen's title is the tab's name ("Recordings" or "Starred"), as the layout sheet says. The remembered key `filter` (`all`, `starred`) now remembers the tab. |
| 3 | Holding a recording | Opens a list dialog | **Selects it**, as every list does (Standard §5.3): the top bar turns into "1 selected" with Star, Share, Delete and ⋮. ⋮ with one picked: Details and transcript · Rename · Description · Trim or cut · Share and where it's kept · Save to a folder. With several: Save to a folder (S6). Recordings that are someone else's can't be deleted, trimmed or re-shared: those actions hide, as today. |
| 4 | Delete | "Delete X? It goes to the recycle bin for 30 days…" first | Straight to the bin with **"Moved to the bin · Undo"** ("2 moved to the bin · Undo" for several). The bin's first-time note explains the 30 days once. **Discard** while recording still asks: it can't be put back. |
| 5 | Section labels | In the accent (red) on the recording screen and in Settings | Small grey labels (layout sheet pages 2, 4 and 5). |
| 6 | Recording screen buttons | Save is filled in the **app colour**; Pause in the accent; no words under them | Pause (or Carry on) is the one accent button, in the middle. Discard and Save are outlined round buttons. **Words under all three.** Discard's word and icon are red text (it's destructive), and it's behind a dialog. |
| 7 | A recording's top bar | A second line with the date and length | Title only (layout sheet page 3). The date and length are under the player and in Details. |
| 8 | A recording's ⋮ | Repeats Share with someone, which is also an icon | Once, as the icon. ⋮: Rename · Description · Trim or cut · Share and where it's kept · Delete (red). |
| 9 | First open | Four pages: Welcome (with a red "Free · Open source…" line), a long privacy page with "I agree, carry on", Bring in a backup, Join your household server | **One screen** (layout sheet page 7): icon, name, a two to three line promise, **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect**, and "Read the privacy policy". If the phone already joined Plenty Connect through another app: "Use Plenty Connect?" with the household's name. Transcription is still asked at the first recording. |
| 10 | Settings main page | A big "⚙ Settings" title on the plain background, the search bar under it, no header card, icons in filled accent squares, red section labels | Top bar "Settings" with the search bar in it, then the centred header card, then the rows (§7.1), with Plenty Core's accent line icons. |
| 11 | Settings sub-pages | Top bar has only a back arrow; the search bar sits under the header card; a row's value is a red line under its name ("M4A: small, plays everywhere") | The page's name and search bar in the top bar, the header card under them (layout sheet page 5). **Values on the right in one colour** ("M4A"); the longer words ("small, plays everywhere") stay in the picker's choices. |
| 12 | Make it yours | "Light or dark: Follow phone", "True black in dark mode", "Theme colour", "Accent colour", "Use the Plenty Apps colours", **Names under the tabs** (the app has no tabs), and the Record shortcuts in "Record in one tap" | Plenty Core's Make it yours (look changes 1.2.0): Theme (Light, Dark, True black; True black for new installs; Follow phone only while carried over), App colour, Accent, Same colours in every Plenty app; Style, Corners, Spacing kept. Names under the tabs **shown** (the app now has a bottom bar). **Widgets and shortcuts** at the top: Add a widget (Quick record, Record or Recent recordings), Widget style, Add Quick record to the home screen, Add Quick record to quick settings. |
| 13 | Notifications page | Only Android's notification settings | Each kind listed (§7.4): While recording (always shown, with an ⓘ saying why), Transcribing, When a recording stops by itself; Android's settings last. |
| 14 | Recycle bin | Its own style: title bar with a bin icon to empty it | Plenty Core's `RecycleBin`: header card, **Bring it back** on each item, **Empty bin** in red at the bottom behind a dialog. A deleted recording comes back with its audio, transcript and markers. |
| 15 | About | Privacy is the third row; Fossify, LAME, Media3 and whisper.cpp credited | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: FUTO's Whisper models (Apache-2.0), plus each crate actually used (§11). No Fossify or Media3: none of their code is in the rewrite. whisper.cpp stays credited if `whisper-rs` is chosen (it wraps it); LAME stays if MP3 uses it. |
| 16 | Words (look changes 1.2.0) | "Move to a new phone", "Sync with your other phone", "Bring in" | "Transfer between devices", "Sync with another device", "Bring in a copy". Hints that name the old rows change with them (§5.10). With S4, "phone" becomes "device" in pairing and sending too. |
| 17 | Tablets and sideways | One column | The list beside the open recording (Standard §5.4). |
| 18 | The app's own Settings section | Labelled "Recording and transcription" | Labelled **"Voice Recorder"**, as Calculator's is "Calculator" and the layout sheet's "Example". |
| 19 | Main page header line | "How recordings are made and transcribed, Plenty Connect, your data, and the look of the app." | "How recordings are made, written down and played" (the header card is about the app's own part). |
| 20 | Today's player speed | Taps through 1, 1.25, 1.5, 1.75, 2, 0.75 | Unchanged: the same order, tap to change, the speed spoken. Kept here so nobody "fixes" it into a picker. |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar on the two tab screens (Recordings, Starred), hidden on sub-screens and when the keyboard is up; no light/dark toggle anywhere. Everything comes from `plenty-ui`. Nothing is typed into the app.

### 5.1 Recordings: the main screen (`Designs/20261214 Plenty Voice Recorder Recordings.png`)

- **Top bar:** "Recordings" (or "Starred" on that tab) · Sort (S7) · Settings cog (last). Search bar "Search recordings" (finds names, descriptions and words in transcripts; on Starred, only starred ones).
- **Bottom bar:** **Recordings** (list icon) · **Record** (inside the bar, level with the other tabs: the microphone in a filled accent pill, "Record" under it; spoken "Record. Hold for Quick record.") · **Starred** (star). Tapping Record opens New recording (or starts straight away when that setting is on); holding it is Quick record (§6.9). The tab is remembered (key `filter`).
- **The list (S1):** grouped under small grey labels: Today, Yesterday, Earlier this week, then by month ("November 2026"). Each card:
  - a round **Play** button on the left (accent icon on a dark tint; Pause, filled in the accent, while that one plays), spoken "Play Team meeting";
  - the **name** (bold, one line), then "9:30 am · 42:18 · M4A" (time today; the day and date further back, "Thursday 10 December"), plus whose it is when that matters ("Sam's", "The household", "This phone only", "Shared");
  - a third line when there is one: the description's first line; or the matching transcript line in quotes while searching; or "Transcribing…" in the accent;
  - on the right: transcript icon, star (accent), and, when joined, the server cloud (accent tick "Saved to your server", grey clock "Waiting to save to your server"). "Too big for your server: kept on this phone" in words when it applies.
- **Tap** opens the recording (§5.5). **Hold** selects (§5.2). **Play** plays it right there, in the player card.
- **Main action:** the Record tab in the middle of the bar. While recording it shows the time (S5, §5.7).
- **Name it:** a recording that still has its automatic name shows an outlined **Name it** button on its card (§6.8).
- **The player card** sits just above the bar while something is loaded: name, "12:04 of 42:18", progress line, Back 10 seconds, Play or Pause (accent), speed ("1×", tap to change). "Fetching from your server…" while a recording that's only on the server downloads.
- **Footer:** "4 recordings · 3 saved to your server" (as today).
- **Empty:** "No recordings yet" · "Tap the microphone to record one." **Starred tab, none:** "No starred recordings" · "Star a recording (in its details, or hold it) to find it here." **No match:** "Nothing matches".

### 5.2 Selecting (`…Selecting.png`)

As §4 #3: × · "1 selected" · Star · Share · Delete · ⋮. The bottom bar stays. The chosen cards get an accent outline and a tick in place of Play. Share with several sends the sound files with another app (the share sheet); with one, it's Share with someone (§5.5).

### 5.3 New recording (`…New recording.png`)

- **Top bar:** back · "New recording".
- **Name (or name it later)**: an empty box showing "Recording 4" (the next free number) as its hint. Left empty, the recording takes that name and counts as not yet named (§6.8).
- **This recording** (grey label), a card: Format · Quality (M4A and MP3 only; "High · 128 kbps") · Sample rate (hidden for 3GP, which shows "16 kHz mono (3GP)") · Channels (hidden for 3GP) · Microphone. Each opens the shared picker with today's choice words. The note about a Bluetooth headset ("records like a phone call: at most 16 kHz, in mono") shows under the card when that microphone is picked.
- **Transcription** (grey label): "Transcribe this recording" with a switch and today's short line ("From the start, with English-74. You can pause it while recording." / "Off for now. Tap Transcribe while recording for the part you want."). With no model: "Needs a model" · "Download a speech model (English-74 is recommended) to transcribe." Opens Settings › Transcription.
- **"Change what new recordings start with"** (outlined) opens Settings › Recording.
- **The big round Record button** (80dp, accent, microphone), centred at the foot, "Tap to start recording" under it (§2).
- The first recording ever asks first: "Transcribe your recordings?" with today's words, **Yes, set it up** / **Not now**.

### 5.4 Recording (`…Recording.png`)

- **Top bar:** back · "New recording". Back leaves it recording: "Still recording. The notification brings you back."
- The **Name** box, empty with the hint "Name it now, or later" (it can be filled in while recording, or never).
- The **status line:** a red dot and "Recording", "Paused", "Paused for a call" or "Paused: another app is using the microphone"; on the right what it's made as ("M4A · 44.1 kHz · Mono · Phone's microphone").
- The **time**, big. The **waveform** of the sound as it comes in (not read out by screen readers).
- **Mark** (outlined, "Mark (2)" once there are marks): "Marked 3:10".
- The **Transcript** card when transcription is on: the lines so far with their times; the **Transcribing / Transcribe** pill to pause and carry on; "Writing it down…", "What's said appears here a few seconds after it's said.", or "Transcription is paused. Tap Transcribe to write down what's said from now."
- **Discard** (outlined, red) · **Pause / Carry on** (accent, big) · **Save** (outlined), each with its word under it. Discard asks: "Discard this recording?" · "It won't be saved." · Discard (red) / Keep recording.
- Footer line: "Keeps recording with the screen off, and pauses for phone calls."
- Saving: "Saved “Recording 4” · Name it" when it has no name yet (Name it opens Rename), "Saved" when it has one, or "That was too short to save."

### 5.5 A recording (`…A recording.png`)

- **Top bar:** back · the recording's name · Star · Share with someone · ⋮ (§4 #8).
- **Player card:** the waveform with markers (flags) and the played part in the accent, draggable, spoken "At 12:04 of 42:18. Swipe up or down to move five seconds."; times under it; Back 10 seconds · Play or Pause (accent) · Forward 10 seconds; then pills: speed ("1.25×"), **Skip silence** (on shows filled), **Mark** (people who can edit).
- **Description** (grey label), a card: the text, or "Add a description: what it's about, who was there…" (tap to edit), or "No description" for view-only.
- **Transcript** (grey label, ⓘ "About transcripts"): a card with **Find in the transcript** (S3, §6.3) at the top, then the lines: a time (accent, tap to play from there) and the words (tap to fix a word or delete the line, in a Plenty dialog with Save, Delete line in red, Cancel). The line playing now is tinted. Footer: "Tap a time to play from there. Tap a line to fix a word." Buttons: **Copy** · **Share** (to Plenty Notes or any app) · **Save as a file** (Plain text, Text with times, Subtitles .srt, Web subtitles .vtt). While transcribing: "Transcribing… 3 pieces to go" and **Stop transcribing**. No transcript: "No transcript yet." with **Transcribe**; with one, **Transcribe again** (asks first: "The transcript is made again from the start…").
- **Details** (grey label), a card of rows with values on the right: Format ("M4A · AAC") · Sample rate · Channels · Bit rate · Length · Size · Recorded ("14 December 2026, 9:30 am") · Recorded by ("You" or their name) · Recorded on (the phone) · Where (only your own, only if saved; tap to open a maps app) · Markers (tap: the list, play from one, Take markers off in red) · Kept ("On this phone and your server", "On this phone", "This phone only", "On your server: tap to fetch and play", "Shared with you", plus " · Shared").
- **Share with someone:** Send with another app · Send to a device nearby (S4) · People on Plenty Connect (each can edit or only listen, with the ⓘ). **Share and where it's kept:** private, household, chosen people, or this phone only.

### 5.6 Trim or cut (`…Trim or cut.png`)

As today. Top bar: back · "Trim or cut", then the chips **Trim: keep a part** / **Cut: take a part out**. The name and length; the waveform card with two handles; "3:10.4 to 12:04.0" and "Keeps 8:53" (or "Leaves …"); **Start here** · **Play the part** · **End here**; today's hint; one full-width **Save** at the foot. Save asks: **Save as a new recording** ("This one stays as it is.") or **Replace this recording** ("The original goes to the recycle bin for 30 days…"). The transcript and markers move with the sound. Names "Team meeting (trimmed)" / "(cut)". "That would leave less than a second."

### 5.7 While recording, on the main screen (S5) (`…While recording.png`)

The Record tab shows the time inside the accent button ("12:04") with "● Recording" under it, spoken "Recording, 12:04. Tap to see it." Tap opens the recording screen. The player card hides while recording.

### 5.8 First open (`…First open.png`)

- The icon, "Plenty Voice Recorder", and: "Your recordings stay on this phone. What's said is written down on the phone itself. Nothing is sent anywhere unless you choose Plenty Connect, and there are no ads or tracking."
- **Start fresh** (accent) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the one-colour Plenty Connect logo) · "Read the privacy policy" (opens `https://apps.plentysoftware.org/privacy/` and stays on the screen).
- Then the main screen. No other questions. Permissions are asked when needed: the microphone at the first recording, notifications then too, location only when that setting is switched on, the camera only to scan a code.

### 5.9 Widget, tile and shortcuts (shell)

- **Widgets (S2):** §6.2.
- **Quick Settings tile:** "Quick record" ("Recording" while it records); tap starts recording straight away, tap again while recording to open the recording screen.
- **Shortcuts:** the app icon's long-press "Quick record" (id `record`) and the pinned home-screen "Quick record" (id `record-pinned`), both starting straight away, as today's Record shortcut does. Only the label changes; the ids stay.

### 5.10 Messages and words that change

- `rec_nearby_hint`: "On the other device, open Plenty Voice Recorder, go to Settings, Your data, Transfer between devices, then Scan another device's code. Both need to be on the same Wi-Fi. Keep this open until it's done."
- `rec_send_nearby`: "Send to a device nearby"; `rec_send_nearby_info`: "A QR code for a device on the same Wi-Fi to scan in Plenty Voice Recorder. Encrypted, straight from this phone, with its transcript and markers."
- `rec_perm_camera_why`: "…pairing with another device, and receiving a recording from another device…"
- `rec_none_starred_hint`: "Star a recording (in its details, or hold it) to find it here."
- `rec_delete_bin` goes (no dialog); its point moves to the Undo message and the bin's first-time note.
- Every other word on screen stays as today's `strings.xml`.

## 6. The new pieces

Build after the rest checks out (§13).

### 6.1 S1: grouped by day
Labels: Today · Yesterday · Earlier this week (Monday to Sunday by Format's first day of the week) · then months ("November 2026"), newest first. Times follow Format's 12 or 24-hour clock; dates as "Thursday 10 December" (and the year when it isn't this year). With a sort other than newest or oldest (S7), the labels go and the list is plain.

### 6.2 S2: widgets (`…Widgets.png`)
Three widgets, all in the app's colours and following **Widget style** (Match the app, Light, Dark):
- **Quick record (1 × 1):** a round accent microphone. Tap: starts recording straight away (§6.9). While recording it shows a red dot and the time; tap it to save ("Saved “Recording 4”", with Name it in the app). Spoken "Quick record" / "Recording, 12:04. Tap to save."
- **Record (3 × 1, resizable):** **Ready:** a round accent Quick record button, "Record", and "Last: <name> · <length>"; tap the words to open the app. **While recording:** a red dot, "Recording" (or "Paused"), the time, **Pause / Carry on** (accent) and **Save** (outlined); tap the time for the recording screen.
- **Recent recordings (4 × 2 and bigger):** "Recordings" with a Quick record button, then the newest recordings (as many as fit), each with ▶ (plays it in the app's player) and its name, day, time and length. Tap a name to open that recording.
- Make it yours › Widgets and shortcuts: **Add a widget** (the shared picker: Quick record, Record, Recent recordings; pins it) and **Widget style**.
- Times update at least once a minute through the shell (Android limits widget updates); the exact seconds are on the recording screen. A recording's name on a widget is this phone's view only: nothing new is stored.

### 6.3 S3: find in a transcript
A search box at the top of the Transcript card, "Find in the transcript". Typing highlights each match and scrolls to the first; "2 of 5" with up and down arrows to step through; tap a match's time to play from there. Opening a recording from the main screen's search jumps straight to the line that matched, with the words already in the box. "Not in this transcript." when nothing matches.

### 6.4 S4: "device" for other phones
Pairing and sending say device: "Send to a device nearby", "Scan another device's code", "Waiting for the other device…", "Pair a device". Plenty Core owns those shared words: change them in `words/core.json` (rule 9), as Talk asked too.

### 6.5 S5: the Record button while recording
§5.7.

### 6.8 Record now, name it later (Declan, 14 December 2026)
- Recording never asks for a name first. Left empty, the name is the next free "Recording N" (today's rule).
- Such a recording is **not yet named** until the person renames it (or types a name while recording). Keep this in a new optional field `named: false` in the record; no field, or `true`, means named, so older recordings and older apps are unaffected (records keep fields they don't know, Standard §17 rule 4; nothing else changes shape).
- Not yet named shows an outlined **Name it** on its card in the list, and the save message offers **Name it**. Name it opens the shared Rename dialog with the box empty and the automatic name as its hint. Renaming sets `named: true`; the button goes.
- Search and sort treat the automatic name like any other.

### 6.9 Quick record (Declan, 14 December 2026)
- Starts recording at once with the Recording settings (format, quality, rate, channels, microphone, and transcription if "Start transcribing when recording starts" is on), with no screen first and no name. The recording screen opens over the app (from inside it) or the notification shows (from a widget, shortcut or tile).
- From: **holding the Record tab**, the **Quick record widget**, the Record widget's button, the Recent recordings widget's button, the home-screen **Quick record** shortcut, the app icon's long-press, and the **Quick record** tile.
- The first-ever recording still asks about transcription, inside the app; from a widget, shortcut or tile it records without transcription and asks the next time the app opens.
- "Start recording straight away" (Settings › Recording) stays: it makes a plain tap on the Record tab a Quick record too.

### 6.6 S6: save chosen recordings to a folder
In selection's ⋮: **Save to a folder** saves just those, in the same format as Your data's Save recordings to a folder (sound files plus `recordings.json`). "Saved 3 recordings." Recordings only on the server are fetched first, as today ("2 couldn't be fetched from your server: try again at home").

### 6.7 S7: sort the list
The sort icon in the top bar (after search, before the cog). The shared picker: **Newest first** (default) · **Oldest first** · **Longest first** · **Name (A to Z)**. Remembered (new key `sort`, values `newest`, `oldest`, `longest`, `name`; travels in the settings file).

## 7. Settings

### 7.1 The main page (`Designs/20261214 Plenty Voice Recorder Settings main page.png`)

Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Header card: the microphone on an accent tile, **Voice Recorder**, "How recordings are made, written down and played". No words under rows; accent line icons; › on rows that open a page.

1. **Plenty Connect** (Plenty Connect logo) · **Other ways to sync** (sync)
2. **Your data** (data) · **Backups** (backup) · **Recycle bin** (bin)
3. **Voice Recorder** (label): **Recording** (microphone) · **Transcription** (lines)
4. **Notifications** (bell)
5. **Permissions** (shield)
6. **Look and feel** (label): **Make it yours** (paintbrush) · **Accessibility** · **Language and region** · **Format** (ruler)
7. **Privacy and security** (lock)
8. ~~Advanced~~: none
9. **Help and About** (label): **Help** · **Send feedback** (outline speech bubble) · **About**

The app's two icons (microphone, transcript lines) are converted from today's `rec_ic_mic` and `rec_ic_transcript` with `tools/icons/convert.py --from`, or drawn to match Plenty Core's line icons (24 grid, 2 wide, round ends).

### 7.2 Recording (`…Settings Recording.png`)
Header: microphone · "Recording" · "What new recordings are made as, and which microphone they use. Any of them can be changed for one recording, just before it starts."

| Section | Row | Values · default | Key | ⓘ / short line |
|---|---|---|---|---|
| For new recordings | Format | M4A, WAV, FLAC, MP3, 3GP (the picker shows today's words: "M4A: small, plays everywhere"…) · **M4A** | `format` | today's `rec_format_info` |
| | Quality | High / Standard · **High** (M4A and MP3 only) | `quality` | `rec_quality_info` |
| | Sample rate | 8, 16, 22.05, 32, 44.1, 48 kHz (with "phone-call quality", "speech", "CD quality", "video") · **44.1 kHz** | `rate` | `rec_rate_info` |
| | Channels | Mono / Stereo · **Mono** | `channels` | `rec_channels_info` |
| | note | "These are what each recording starts with. Change any of them for one recording on the recording screen, before you tap Record." | | |
| Microphone | Microphone | Automatic, Phone's microphone, Wired headset, USB microphone, Bluetooth headset (only those connected) · **Automatic** | `mic` | `rec_microphone_info` |
| | Reduce background noise | switch · **off** (hidden where the phone has none) | `noise` | `rec_noise_info` |
| | Keep the volume steady | switch · **off** (hidden where the phone has none) | `agc` | `rec_agc_info` |
| While recording | Keep the screen on | switch · **off** · "While the recording screen is open" | `screen_on` | |
| | Start recording straight away | switch · **off** · "Skips the screen for choosing" | `start_now` | `rec_start_now_info` |
| | Save where each recording was made | switch · **off** · "Off unless you switch it on. Nobody you share with sees it." · **protected** | `location` | `rec_location_info`; asks for location when switched on; refused: `rec_location_denied` |
| Playing | Skip silence | switch · **off** | `skip_silence` | `rec_skip_silence_info` |

### 7.3 Transcription (`…Settings Transcription.png`)
Header: lines · "Transcription" · "What's said in your recordings, written down on this phone. Nothing you say is ever sent anywhere."
- **Transcription** (switch, **off** until the first recording asks; key `transcription`; ⓘ today's words) · **Start transcribing when recording starts** (switch, **on**; key `transcribe_on_start`) · note "Transcription happens on this phone…" (or the problem in words when the model or the phone can't run it).
- **Models:** English-39 ("Download · 44 MB") · English-74 (recommended) · English-244 ("Download · 264 MB") · any imported model ("A model you imported.") · **Import a model file** · **More models on FUTO's site**, each with today's ⓘ words. Values on the right: "Download · 82 MB", "Downloading… 40%", "In use", "On this phone". Tap a model on the phone: Use this model / Delete it from this phone (red, "Frees 82 MB. Transcripts already made stay."). Note: "Bigger models get more words right but take longer…".
- Hidden key `asked_transcription`; `model` is `phoneOnly`.

### 7.4 Notifications (`…Settings Notifications.png`)
Header: bell · "Notifications" · "What Voice Recorder tells you, and when".
- **While recording** · value "Always shown" · "With Pause, Mark and Save" · ⓘ "Android needs this to keep recording with the screen off, so it can't be turned off."
- **Transcribing** · switch **on** · "How far it has got, with Stop"
- **When a recording stops by itself** · switch **on** · "The phone filled up, or the app was closed"
- **Android's notification settings** ›
- Plus the shared Plenty Connect rows, if `plenty-ui` has them for every app.

### 7.5 The shared pages, as they apply here
- **Plenty Connect:** shared. The page names a recording the server didn't keep and why, "and how many more" (today's `rec_sync_named`, `rec_sync_more`, `rec_record_too_big`, `rec_server_full`). **Other ways to sync:** Sync with another device, Sync through a folder (shared; files travel too).
- **Your data:** Choose what to export (tick boxes: **Recordings** ("4 recordings, 120 MB") · Settings · Plenty Connect details) · Choose what to import · **Transfer between devices** · **Recordings as sound files:** Save recordings to a folder · Add recordings from a folder (today's words and ⓘ) · **On this phone:** What's stored · Space used on this phone (Recordings, Recycle bin, Transcription models, Waiting to be transcribed, Waveforms) · Reset all settings (red). Reset leaves recordings and models alone.
- **Backups:** Plenty Core's scheduled backups (daily or weekly to a folder, locked with the backup password, newest 8 kept), plus the locked copy on Plenty Connect when it's 8 MB or less (with audio it usually isn't; say so in the shared words).
- **Recycle bin:** §4 #14.
- **Permissions:** Notifications, Microphone, Camera, Location, each with today's reason (`rec_perm_*_why`), then Android's App permissions.
- **Make it yours:** §4 #12 (`…Settings Make it yours.png`).
- **Privacy and security:** App lock · Hide from screenshots · Our promise (today's words, with "Android's cloud backup is turned off for this app").
- **Language and region / Format:** shared. Times and dates in lists follow them.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #15.

## 8. Recording, playing and transcription: rules the engine must keep

**Recording**
- Formats: **M4A** (AAC; High 128 kbps, Standard 64 kbps at 22 kHz), **WAV** (16-bit PCM), **FLAC** (lossless), **MP3** (High 128 kbps, Standard 64 kbps), **3GP** (AMR-WB, always 16 kHz mono). Rates 8, 16, 22.05, 32, 44.1 and 48 kHz; mono or stereo. What's really used is the nearest the microphone allows (a Bluetooth headset: at most 16 kHz mono; no second microphone: mono), and the details show what was used.
- Keeps recording with the screen off (a foreground service in the shell, `FOREGROUND_SERVICE_MICROPHONE`).
- **Pauses for a phone call** and carries on after; pauses when another app takes the microphone, and says so.
- **Never lost:** if the phone fills up, it stops and saves ("Saved "X". The phone's storage was full, so it stopped."). If the app is closed mid-recording, what was recorded is kept and shows as "Recovered recording" the next time (WAV, FLAC and MP3 keep everything up to a few seconds before). Room is checked before starting ("There isn't enough room on this phone to record…").
- Markers are milliseconds from the start. Names: the next free "Recording N"; at most 80 letters, one line. Descriptions at most 2,000 letters.
- Location (when on): one coarse-or-fine fix at the start, kept as "latitude,longitude" in `place`, only on this phone, your own server and your own other devices; **never** in shared or household downloads or other people's views.

**Playing**
- Speeds 0.75× to 2× with the voice's pitch kept. Skip silence skips quiet stretches while playing; the file isn't changed. Back and forward 10 seconds. A recording only on the server is fetched first ("Fetching from your server…"; "Couldn't fetch it from your server. Try again at home.").
- The waveform is worked out once per recording and cached ("Waveforms" in Space used); it can always be made again.

**Transcription**
- On the phone only. The sound is turned into 16 kHz mono and cut into pieces at pauses (today's `SpeechChunker`, our own); each piece waits in a queue on disk so nothing is lost if the app closes; one worker writes the pieces down in order. While recording, lines appear a few seconds after they're said; it can be paused and carried on.
- Models: **English-39** (43,550,795 bytes), **English-74** (81,781,811, recommended), **English-244** (264,477,561) from `https://keyboard.futo.org/voice-input-english-{39,74,244}.bin`, each checked against its SHA-256 (in `Models.kt`), downloads carry on where they stopped, nothing about the person is sent. Import any whisper.cpp `.bin` model; refuse anything else in words (`rec_model_not_model`, `rec_model_wont_load`).
- A transcript is lines of `[start ms, end ms, "text"]`, in time order, at most 400,000 letters. Copy, share, and save as .txt, timed .txt ("[1:05] So the plan is…"), .srt and .vtt.
- Trimming or cutting moves the transcript lines and markers with the sound.

## 9. Data: what's kept, the takeover, import, export and sync

**What today's app keeps** (the takeover reads these once, checks them, and moves them into Plenty Core's store; nothing is reinstalled or rejoined):

| Where | Holds | Kept? |
|---|---|---|
| `files/recordings.json` | every recording's details: `id`, `name`, `localFile`, `ext`, `seconds`, `made`, `size`, `starred`, `note`, `hash` (the server's file name), `rev`, `dirty`, `deleted`, `base` (for merging), `transcript`, `markers`, `format`, `rate`, `channels`, `bitrate`, `author`, `device`, `place`, `owner`, `share`, `local`, `sha` | Yes, all of it |
| `files/recordings/<id>.<ext>` | the audio | Yes: **left where it is or moved, never re-encoded** |
| `files/bin-audio/` | deleted recordings' audio, with the shared bin entries of kind `recording` | Yes: Plenty Core's bin takeover; keep the kind so old entries can be brought back |
| `files/transcribe/` | pieces waiting to be written down (`%019d_<id>_<startMs>.pcm`, 16-bit 16 kHz mono) | Yes: transcription carries on after the update |
| `files/models/<id>.bin` | downloaded and imported models (tens to hundreds of MB) | Yes, in place (this phone's own) |
| `files/peaks/` | cached waveforms | No: made again |
| prefs `plenty_recorder` | the settings in §7 (keys as listed), plus `speed`, `filter`, `asked_transcription` | Yes. `model` is `phoneOnly`; `location` is protected (a file can turn it off, never on) |
| prefs `plenty_recorder_models` | names of imported models | Yes (this phone's own) |
| prefs `plenty_recorder_sync` | this phone's own sync notes (for example `pulled_v02`) | Yes, with the shared sync state, so nothing is pulled or pushed twice |

- **Shortcuts and tile:** keep the launcher shortcut id `record`, the pinned shortcut id `record-pinned`, the activity `org.plentysoftware.recorder.RecordShortcutActivity`, the tile service `org.plentysoftware.recorder.RecordTile` and the settings alias `.SettingsEntry`, so pinned ones keep working (Plenty Core's `plenty_shell::widget`, `docs/SHELL.md`).
- **The app's own export stays readable both ways:** `plenty-voice-recorder-YYYY-MM-DD-HHmm.zip` with `recordings/<id>.<ext>` and `recordings.json` `{"app":"recorder","copy":bool,"recordings":[…]}`. Any size (streamed, never held whole); details file at most 8 MB; "That isn't a Plenty Voice Recorder file."; "Added 3 recordings." Old files must import into the new app, and new files into 0.20.3.
- **Folder save and add:** sound files plus `recordings.json` (names, descriptions, transcripts, markers, stars); add takes that or any sound files, leaving out ones already here.
- **Plenty Connect:** collection `recordings`; ids as today; the record carries `name`, `file` (the audio's hash), `ext`, `seconds`, `made`, `size`, `starred`, `note`, and when present `transcript`, `markers`, `format`, `rate`, `channels`, `bitrate`, `author`, `device`, `place`. Protocol v1 doesn't change (Standard §19). Audio goes by hash, in pieces that carry on after a dropped connection, up to 4 GB less a byte; a record at most 6 MB. **Changes on two devices merge detail by detail** (today's `RecMerge`: each detail takes the side that changed it since `base`; if both changed it, this phone's wins). "Taken" or bad ids get a new id and go up again (today's `rekey`). This phone only: never sent, and the server's copy of its sound goes. Settings ride along by themselves (`ConnectSettingsCopy`).
- **Phone to phone and folder sync:** the same records and files, through Plenty Core's sync source, filtering out what must never leave the phone.
- **Limits:** name 80 letters; description 2,000; transcript 400,000 letters; upload 4 GB less a byte.

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** Recordings and Starred tabs (searching, empty, playing, with Name it) · Selecting · New recording · Recording (recording, paused, paused for a call, transcript on and off) · A recording (own, shared view-only, shared can-edit, server-only) · Trim or cut (both kinds) · First open · Settings and every page in §7 · Recycle bin · the three widgets (each state) · the tile · tablet and sideways two-pane.

**Features (from the website listing, checked against the code):**
- [ ] One tap to record: the app, a home-screen Quick record button, a Quick Settings tile; pause, carry on, mark, save or discard; pauses for a phone call and carries on after
- [ ] Every format: M4A, WAV, FLAC, MP3, 3GP; 8 to 48 kHz; mono or stereo; defaults, or change any for one recording
- [ ] Any microphone: the phone's, wired, USB, Bluetooth; background noise reduction and steady volume where the phone has them
- [ ] Keeps recording with the screen off
- [ ] Transcription on the phone, as you record or later; English-39, English-74 (recommended), English-244 with one tap; import your own; turn it on and off while recording
- [ ] Transcripts: tap a time to play, fix a word, delete a line, copy, share, save as .txt, timed .txt, .srt, .vtt; search finds words inside transcripts
- [ ] Details: description, who and on what, format, sample rate, channels, bit rate, length, size, when, where (if on)
- [ ] Play back: waveform with markers, back and forward 10 seconds, 0.75× to 2×, skip silence
- [ ] Trim and cut: new or replace (original to the bin); transcript and markers move with the sound
- [ ] Never lost: full phone or closed app keeps what was recorded
- [ ] Name, describe, star and search
- [ ] Share: another app at full quality, QR code to a device nearby (encrypted, no server), people on Plenty Connect (edit or listen only)
- [ ] Sync with another device (QR pairing, encrypted, no server); sync through a folder
- [ ] Save every recording to a folder; add from one
- [ ] Plenty Connect: every recording saved to the household server (long ones in pieces that carry on), with transcript and markers; household, chosen people, or this phone only; the place is yours alone
- [ ] Your data: export everything or what you tick, any size; Transfer between devices
- [ ] The shared look, connect and privacy pieces (Standard §8 to §11)
- [ ] For tinkerers: settings as a readable file; What's stored
- [ ] **New:** bottom bar (Recordings · Record · Starred) · name it later (Name it) · Quick record (hold Record, widget, shortcut, tile) · S1 grouped by day · S2 three widgets (Quick record, Record, Recent recordings) · S3 find in a transcript · S4 "device" words · S5 Record tab with the time · S6 save chosen to a folder · S7 sort

**Permissions:** microphone; notifications; foreground service (microphone, data sync, media processing); modify audio settings (for choosing the microphone); coarse and fine location (only when that setting is on); camera (only to scan a code); internet. Nothing else.

**Notifications:** While recording (Pause or Carry on · Mark · Save); Transcribing (Stop transcribing); When a recording stops by itself.

## 11. Crates and the shell

Candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline. Prefer a pure-Rust crate when it's as good; say so in the outline when one wraps C or C++ (Standard §17).

| Job | Candidate | Notes |
|---|---|---|
| Transcription | `whisper-rs` (wraps whisper.cpp) first; compare a pure-Rust Whisper (Candle's `candle-transformers`) | Decided 12 December: test both on the Pixel 9a for speed, memory and accuracy with FUTO's English-74; record which and why. FUTO's `.bin` files are whisper.cpp's format, so `whisper-rs` reads them as they are; a pure-Rust choice must read the same files (people's imported models too). |
| WAV | `hound` | Pure Rust. Writes as it goes, so a closed app leaves a playable file (the header is fixed up on recovery). |
| FLAC | our own encoder (today's `FlacWriter.kt` is ours: rewrite it in Rust) or `flacenc` | Pure Rust either way; keep "everything up to a few seconds before" on a crash. |
| MP3 | `mp3lame-encoder` (wraps LAME, LGPL) | Wraps C: say so. Keep LAME's credit. |
| M4A (AAC) and 3GP (AMR-WB) | the phone's own encoders and MP4 writer through the shell | Decided 12 December ("otherwise the phone's own encoders through the shell"). No GPL-compatible Rust AAC encoder is known. This is new shell code: list it in the outline (§12). |
| Reading sound files (play, waveform, trim, transcribe later) | `symphonia` (MPL-2.0) | Pure Rust: AAC/M4A, MP3, FLAC, WAV. 3GP (AMR-WB) through the phone's decoder in the shell. |
| Microphone in, speaker out | `oboe` (wraps Google's Oboe) or `cpal` (AAudio) | Device choice by id; input presets. Noise reduction and steady volume are Android's own effects on the recording session: shell. |
| Resampling (to 16 kHz for transcription; to the recorded rate) | `rubato` | Pure Rust. |
| Speed with the pitch kept | a time-stretch crate (for example `signalsmith-stretch`, which wraps C++) or our own | Test the sound at 0.75× and 2×. Skip silence is our own. |
| Downloads, SHA-256, zip, JSON | Plenty Core's own (`ureq` with rustls, `zip`, `serde_json`, its hashing) | Rule 9: use Core's, don't add a second. |
| Speech cutting, waveform peaks, transcript formats (.srt, .vtt), merging | our own code | Small and specific. |

**The shell (Kotlin, as small as possible):** the activities, the recording foreground service, the Quick Settings tile, the widget's layout, notifications with their buttons, phone-call and microphone-taken events, the encoder and MP4 writer for M4A and 3GP (above), Android's noise and volume effects, one location fix, and the system pickers. Everything else is Rust.

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. **Audio in the shell and Core:** a recording service (foreground, screen off, call pauses, microphone choice, Android's effects), playback with speed and a position for the waveform, the phone's encoders and decoders for formats with no Rust crate. Notes, Recipes and Plants share turn 6, and Music, Camera (video sound) and Talk (call notes) will want the same pieces.
2. **A waveform piece in `plenty-ui`** (live while recording; seekable with markers and handles for playing and trimming), spoken properly. Music and Talk's voicemail can use it.
3. **First open as one screen with Join Plenty Connect** (Calculator's `one_screen` has no Join) and "Use Plenty Connect?" when the phone already joined.
4. **The player card** (a card at the foot of a list, just above the bottom bar) and **the main action growing into a pill with words** (S5): shared pieces, so Music and Clock's timers can use them.
5. **Notifications page rows** for an app's own kinds, including one that is always shown with an ⓘ.
6. **"device" in pairing and sending** (S4) in `words/core.json`, for every Rust app.
7. **Widgets with live state** (the Record and Quick record widgets change while recording; Clock's timers and Weather need the same).
8. **A bottom bar tab that is an action** in `plenty-ui`: it sits in the bar like any tab (no part above it), its pill filled in the accent; tap and hold; its contents and label can change (the time and "● Recording" while recording). Calendar's + tab can use it too.

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §5.3 Notifications: allow three actions where each is needed while something runs (Voice Recorder: Pause, Mark, Save), by Declan's call.
2. Standard §5.1 and the layout sheet: note Voice Recorder's big round Record button on New recording as an agreed exception (like Talk's End call).
3. Standard §19.6: note Declan's exception for Plenty Voice Recorder (S1 to S7 in the rewrite release).
4. **Voice Recorder now has a bottom bar** (Declan, 14 December 2026): Standard §5.1 ("Apps that are one list (Wallet, Voice Recorder)… have no bottom bar"), §18 (Bars: "Recordings / Record / Starred") and the layout sheet's page 3 (one-list apps and the family's bottom bars table) need changing. Note Record as an action tab inside the bar (its pill filled in the accent, nothing sticking out), and the player as a card above the bar.
5. `apps.py` and the website listing at release: "Sync with another device", "Transfer between devices", Quick record, the three widgets, name it later, sort, find in a transcript, save chosen recordings to a folder.

## 13. Order of work

1. **Outline** to Declan (crates, shell, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** recording to each format, recovery, markers; reading files; waveforms; trim and cut with the transcript and markers; the speech cutter and transcription with the chosen crate; transcript formats. Test vectors for each.
4. **Recordings, Selecting, the player card**, search.
5. **New recording and Recording**, the notification, the tile and shortcuts.
6. **A recording** and **Trim or cut**.
7. **Settings**, every page in §7, and the model downloads.
8. **Data:** the takeover (§9), export and import both ways, folder save and add, Backups, Transfer between devices.
9. **Plenty Connect and other ways to sync:** records, audio in pieces, merging, rekeying, sharing, this phone only.
10. **Check against the inventory (§10)** with every check green, before anything new.
11. **The new pieces** (§6): the bottom bar and Starred tab, name it later (§6.8), Quick record (§6.9), S1, S7, S5, S3, S6, S4, then S2 (the three widgets).
12. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything you had is still here, with a new bottom bar (Recordings, Record and Starred), Quick record, recording now and naming later, three widgets, find in a transcript, sorting, recordings grouped by day, and saving just the recordings you pick to a folder." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the engine (each format's header and length, recovery after a kill, markers through trim and cut, the speech cutter, .srt and .vtt, merging), the takeover, import and export (old files in, new files read by 0.20.3's rules), and the settings rules (`quality`, `format`, `mic`, `filter`, `sort` values; `location` protected; `model` phone only).
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark); read every screenshot, because this is a first release on Plenty Core for this app.
- **The Device check**, extended: record each format at each rate, play it, trim it, transcribe a known clip with English-39 (the words match the vector), kill the app mid-recording and find "Recovered recording", a call pauses and carries on, the screen off for five minutes keeps recording.
- **Household check** (debug and release): a recording with a transcript and markers syncs both ways; a change on two devices merges; a shared recording never shows its place; an old Kotlin phone and the new Rust phone in one household.
- **Takeover test:** install 0.20.3, make recordings in every format (one starred, one with a description, one with a transcript and markers, one with a place, one this phone only, one shared with you), leave pieces waiting to be transcribed, put one in the bin, download English-39, import a model, pin the Record shortcut and the tile; update; everything is there, transcription carries on, the bin entry comes back with its audio, the shortcut and tile work, the model is still in use.
- **Accessibility:** every icon spoken; the waveform as a slider; 48dp targets; contrast (dark text on the accent; the accent's red as text on true black and on dark cards passes 4.5:1; Discard's red is told apart from the accent by its word and icon); largest text with nothing cut off.

## 15. Still open

- **Red for destructive things next to a red accent.** Voice Recorder's accent is a coral red, close to the family's red for Delete and Discard. The designs keep them apart with words and the bin icon, and destructive text is never on an accent button. If Plenty Core's danger red reads too close to #FF5A4E in testing, raise it with Declan rather than changing either colour in the app.
- **The crates in §11** once tested on the Pixel 9a, above all the transcription crate and the time-stretch one.
- **Quick record from the lock screen** (the tile works there; the widgets don't on stock Android): fine as is unless Declan wants more.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Voice-Recorder/Handovers/` (1.0.0, if it's there, → `9-Old/`)
- The pictures → `/srv/plenty-inbox/4-Apps/Voice-Recorder/Designs/`, replacing the same names; `20261214 Plenty Voice Recorder Record widget.png` is replaced by `…Widgets.png` (delete the old one)
- `20261212 Plenty Voice Recorder rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/` (Claude Code does this, updates the card and adds a line to `Inbox-log.md`)

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Voice Recorder Recordings.png` | The main screen: the bottom bar with Record in the middle, grouped list, sort, the player card, Name it (§5.1) |
| `20261214 Plenty Voice Recorder Selecting.png` | One recording selected, with the ⋮ menu open (§5.2) |
| `20261214 Plenty Voice Recorder New recording.png` | Before it starts, with the big round Record button (§5.3) |
| `20261214 Plenty Voice Recorder Recording.png` | Recording, with the live transcript (§5.4) |
| `20261214 Plenty Voice Recorder A recording.png` | Player, description, transcript with find, details (§5.5) |
| `20261214 Plenty Voice Recorder Trim or cut.png` | Trim or cut (§5.6) |
| `20261214 Plenty Voice Recorder While recording.png` | The Record tab showing the time (S5, §5.7) |
| `20261214 Plenty Voice Recorder Widgets.png` | Quick record, Record and Recent recordings widgets (S2, §6.2) |
| `20261214 Plenty Voice Recorder First open.png` | First open, one screen (§5.8) |
| `20261214 Plenty Voice Recorder Settings main page.png` | The main page in its fixed order, with Plenty Core's icons (§7.1) |
| `20261214 Plenty Voice Recorder Settings Recording.png` | Recording settings (§7.2) |
| `20261214 Plenty Voice Recorder Settings Transcription.png` | Transcription and models (§7.3) |
| `20261214 Plenty Voice Recorder Settings Notifications.png` | Each kind of notification (§7.4) |
| `20261214 Plenty Voice Recorder Settings Make it yours.png` | Widgets and shortcuts at the top, then the look, with Names under the tabs (§4 #12) |

The live design canvas these came from is Declan's, in Claude ("Plenty Voice Recorder design").
