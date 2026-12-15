//! The sound halves that run away from the screen: the recording (the microphone's 20 ms pieces straight into the
//! session, the waveform, transcription's pieces into the queue, the notification with Pause · Mark · Save), the
//! player (our own skip silence and time-stretch out through the speaker, with where it's up to), transcription's
//! worker (one model loaded, the pieces in order, the lines into the transcript) and the waveform cache. The phone's
//! side is [`Sound`] (the shell on Android); the screens read snapshots.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use plenty_audio::peaks::Peaks;
use plenty_transcribe::queue::Queue;
use plenty_transcribe::runner::{Engine, Options, Segment};
use recorder::format::{Format, Spec};
use recorder_logic::player::{FileSource, MemorySource, Player, Source};
use recorder_logic::session::{Paused, Session};
use recorder_logic::state::Rec;
use recorder_logic::transcribe::{apply, known_in, Done, Transcriber};

use crate::kept::{lock, refresh_ui};
use crate::{fill, w};

/// The speaker (made and used on the player's own thread).
pub trait Speaker {
    /// Writes sound (blocks up to `wait`); how many samples went.
    fn write(&self, pcm: &[i16], wait: Duration) -> Result<usize, String>;
    /// Starts it.
    fn start(&self);
    /// Pauses it.
    fn pause(&self);
}

/// How the microphone is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MicAsk {
    /// Rate.
    pub rate: u32,
    /// Channels.
    pub channels: u16,
    /// Android's device id, or 0.
    pub device: i32,
    /// A Bluetooth headset (the call source).
    pub call: bool,
    /// Noise reduction.
    pub noise: bool,
    /// Steady volume.
    pub agc: bool,
}

/// The recording's notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// When its clock started (0: paused).
    pub since_ms: i64,
    /// Shown as quietly as Android allows.
    pub quiet: bool,
    /// Its buttons (id, words).
    pub buttons: Vec<(String, String)>,
}

/// What hears each piece of the microphone's sound.
pub type Each = Box<dyn FnMut(&[i16]) + Send>;

/// What the sound halves need from the phone.
pub trait Sound: Send + Sync {
    /// Opens the microphone; each piece goes to `each` on the microphone's thread.
    fn start_mic(&self, ask: MicAsk, each: Each) -> Result<(), String>;
    /// Pauses the microphone (true) or carries on.
    fn pause_mic(&self, on: bool);
    /// Closes it.
    fn stop_mic(&self);
    /// Shows (or updates) the recording's notification and its foreground service.
    fn show(&self, n: &Notice) -> Result<(), String>;
    /// Ends the recording's notification and service.
    fn hide(&self);
    /// The microphones connected now: (kind, device id, most rate, most channels).
    fn mics(&self) -> Vec<(String, i32, u32, u16)> {
        Vec::new()
    }
    /// The phone's noise reduction and steady volume.
    fn effects(&self) -> (bool, bool) {
        (false, false)
    }
    /// Routes a Bluetooth headset's microphone (on) or lets it go.
    fn bluetooth(&self, _device: i32, _on: bool) {}
    /// A phone call is on now.
    fn in_call(&self) -> bool {
        false
    }
    /// Opens the speaker.
    fn speaker(&self, rate: u32, channels: u16) -> Result<Box<dyn Speaker>, String>;
    /// Asks for the sound (audio focus) while playing, or gives it back.
    fn playing(&self, on: bool);
    /// A file symphonia can't read (3GP's AMR-WB), whole, through the phone's decoder: (sound, rate, channels).
    fn decode(&self, _path: &Path) -> Result<(Vec<i16>, u32, u16), String> {
        Err(w("rec_native_missing"))
    }
    /// The phone's own encoder for M4A and 3GP.
    fn writer(
        &self,
        path: &Path,
        format: Format,
        rate: u32,
        channels: u16,
        bitrate: u32,
    ) -> Result<Box<dyn plenty_audio::SoundWriter>, String>;
    /// Room left on the phone.
    fn free(&self) -> u64 {
        u64::MAX
    }
    /// Now, ms.
    fn now(&self) -> i64;
    /// A new id.
    fn new_id(&self) -> String;
    /// The phone's model.
    fn model(&self) -> String {
        String::new()
    }
    /// Shows "Transcribing… 3 pieces to go" with Stop, or hides it (None).
    fn transcribing(&self, _left: Option<usize>) {}
    /// Says a recording stopped by itself (the phone filled up), as a notification.
    fn stopped_by_itself(&self, _words: &str) {}
    /// Asks the widgets to draw again.
    fn widgets(&self) {}
    /// The speech engine (whisper.cpp on a phone).
    fn engine(&self) -> Box<dyn Engine + Send> {
        Box::new(NoEngine)
    }
    /// Cores, for the model's threads.
    fn cores(&self) -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2)
    }
}

/// No speech engine here (the computer): every piece waits.
pub struct NoEngine;

impl Engine for NoEngine {
    fn load(&mut self, _m: &Path) -> Result<(), String> {
        Err(w("rec_native_missing"))
    }
    fn transcribe(
        &mut self,
        _s: &[f32],
        _o: &Options,
        _st: Arc<AtomicBool>,
    ) -> Result<Vec<Segment>, String> {
        Err(w("rec_native_missing"))
    }
}

/// A boxed engine, for the runner.
pub struct DynEngine(pub Box<dyn Engine + Send>);

impl Engine for DynEngine {
    fn load(&mut self, model: &Path) -> Result<(), String> {
        self.0.load(model)
    }
    fn transcribe(
        &mut self,
        s: &[f32],
        o: &Options,
        st: Arc<AtomicBool>,
    ) -> Result<Vec<Segment>, String> {
        self.0.transcribe(s, o, st)
    }
}

/// The logic's phone, from a [`Sound`].
pub struct LogicPhone<'a>(pub &'a dyn Sound);

impl recorder_logic::Phone for LogicPhone<'_> {
    fn now_ms(&self) -> i64 {
        self.0.now()
    }
    fn new_id(&self) -> String {
        self.0.new_id()
    }
    fn platform_writer(
        &self,
        path: &Path,
        format: Format,
        rate: u32,
        channels: u16,
        bitrate: u32,
    ) -> Result<Box<dyn plenty_audio::SoundWriter>, String> {
        self.0.writer(path, format, rate, channels, bitrate)
    }
    fn model(&self) -> String {
        self.0.model()
    }
}

// ---------------------------------------------------------------- the recording

/// A recording being made.
struct Live {
    session: Session,
    /// When the clock started, less the time paused (ms since 1970), for the notification and widgets.
    since: i64,
    paused_at: i64,
    bluetooth: Option<i32>,
    /// Lines written down while it's still being made (it isn't in the library until it's saved).
    lines: Vec<recorder::transcript::Line>,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);
static QUEUE: OnceLock<Arc<Queue>> = OnceLock::new();

/// What the screens show of the recording.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LiveView {
    /// Recording (or paused).
    pub on: bool,
    /// Ms recorded.
    pub ms: i64,
    /// Why it's paused.
    pub paused: Option<Paused>,
    /// Transcribing.
    pub transcribing: bool,
    /// The waveform so far.
    pub bars: Vec<u8>,
    /// The marks.
    pub marks: Vec<i64>,
    /// What it's made as.
    pub spec: Option<Spec>,
    /// Its id.
    pub id: String,
    /// The clock's start for the widgets (0 while paused).
    pub since: i64,
    /// The name typed.
    pub name: String,
    /// The transcript so far.
    pub lines: Vec<recorder::transcript::Line>,
}

/// The recording now.
pub fn live() -> LiveView {
    let l = lock(&LIVE);
    match l.as_ref() {
        Some(x) => LiveView {
            on: true,
            ms: x.session.elapsed_ms(),
            paused: x.session.paused(),
            transcribing: x.session.transcribing(),
            bars: x.session.bars().to_vec(),
            marks: x.session.marks().to_vec(),
            spec: Some(x.session.spec),
            id: x.session.id.clone(),
            since: if x.session.paused().is_some() {
                0
            } else {
                x.since
            },
            name: x.session.name.clone(),
            lines: x.lines.clone(),
        },
        None => LiveView::default(),
    }
}

/// Recording now.
pub fn recording() -> bool {
    lock(&LIVE).is_some()
}

fn queue(files: &Path) -> Option<Arc<Queue>> {
    if let Some(q) = QUEUE.get() {
        return Some(q.clone());
    }
    let q = Arc::new(Queue::new(&files.join(plenty_transcribe::queue::DIR)).ok()?);
    Some(QUEUE.get_or_init(|| q).clone())
}

fn now_us(sound: &dyn Sound) -> u64 {
    u64::try_from(sound.now()).unwrap_or(0) * 1000
}

/// The notification's words now.
fn notice(v: &LiveView, quiet: bool) -> Notice {
    let fmt = v.spec.map(|s| s.format.label()).unwrap_or("M4A");
    let name = if v.name.trim().is_empty() {
        w("rec_recording_word")
    } else {
        v.name.clone()
    };
    let title = match v.paused {
        Some(Paused::Call) => w("rec_paused_call"),
        Some(Paused::MicTaken) => w("rec_paused_mic"),
        Some(Paused::ByYou) => w("rec_paused"),
        None => w("rec_recording"),
    };
    let first = if v.paused.is_some() {
        ("rec-resume", w("rec_carry_on"))
    } else {
        ("rec-pause", w("rec_pause"))
    };
    Notice {
        title,
        text: format!("{name} · {fmt}"),
        since_ms: v.since,
        quiet,
        buttons: vec![
            (first.0.into(), first.1),
            ("rec-mark".into(), w("rec_mark")),
            ("rec-save".into(), w("rec_save")),
        ],
    }
}

fn quiet(rec: &Mutex<Rec>) -> bool {
    !recorder::settings::flag(&lock(rec).settings, "notify_recording")
}

/// Starts recording with `spec` (the microphone's most already applied by [`spec_for`]).
pub fn start(
    sound: Arc<dyn Sound>,
    rec: &Arc<Mutex<Rec>>,
    spec: Spec,
    mic: (i32, bool),
    transcribe: bool,
    name: &str,
) -> Result<(), String> {
    if recording() {
        return Ok(());
    }
    if sound.free() < spec.room_to_start() {
        return Err(w("rec_no_room"));
    }
    let (folders, files, settings) = {
        let r = lock(rec);
        (r.folders.clone(), r.files.clone(), r.settings.clone())
    };
    let phone = LogicPhone(sound.as_ref());
    let mut session =
        Session::start(&phone, &folders, spec, transcribe).map_err(|_| w("rec_cant_start"))?;
    session.name = name.to_string();
    session.mic = if mic.1 {
        w("rec_mic_bluetooth")
    } else {
        String::new()
    };
    let now = sound.now();
    *lock(&LIVE) = Some(Live {
        session,
        since: now,
        paused_at: 0,
        bluetooth: mic.1.then_some(mic.0),
        lines: Vec::new(),
    });
    let q = queue(&files);
    let s2 = sound.clone();
    if mic.1 {
        sound.bluetooth(mic.0, true);
    }
    let ask = MicAsk {
        rate: spec.rate,
        channels: spec.channels,
        device: mic.0,
        call: mic.1,
        noise: recorder::settings::flag(&settings, "noise"),
        agc: recorder::settings::flag(&settings, "agc"),
    };
    let r = sound.start_mic(
        ask,
        Box::new(move |pcm| {
            let pieces = {
                let mut l = lock(&LIVE);
                match l.as_mut() {
                    Some(x) => x.session.push(pcm).unwrap_or_default(),
                    None => return,
                }
            };
            if let Some(q) = &q {
                for p in pieces {
                    let id = lock(&LIVE)
                        .as_ref()
                        .map(|x| x.session.id.clone())
                        .unwrap_or_default();
                    let _ = q.add(now_us(s2.as_ref()), &id, p.start_ms, &p.samples);
                    wake_worker();
                }
            }
        }),
    );
    if let Err(e) = r {
        if let Some(l) = lock(&LIVE).take() {
            l.session.discard();
        }
        if mic.1 {
            sound.bluetooth(mic.0, false);
        }
        let _ = e;
        return Err(w("rec_mic_busy"));
    }
    let _ = sound.show(&notice(&live(), quiet(rec)));
    sound.widgets();
    if sound.in_call() {
        pause(sound.as_ref(), rec, Paused::Call);
    }
    Ok(())
}

/// Pauses (by the person, a call, another app).
pub fn pause(sound: &dyn Sound, rec: &Mutex<Rec>, why: Paused) {
    {
        let mut l = lock(&LIVE);
        let Some(x) = l.as_mut() else { return };
        if x.session.paused().is_some() {
            return;
        }
        x.session.pause(why);
        x.paused_at = sound.now();
    }
    sound.pause_mic(true);
    let _ = sound.show(&notice(&live(), quiet(rec)));
    sound.widgets();
}

/// Carries on.
pub fn resume(sound: &dyn Sound, rec: &Mutex<Rec>) {
    {
        let mut l = lock(&LIVE);
        let Some(x) = l.as_mut() else { return };
        if x.session.paused().is_none() {
            return;
        }
        x.session.resume();
        x.since += sound.now() - x.paused_at;
    }
    sound.pause_mic(false);
    let _ = sound.show(&notice(&live(), quiet(rec)));
    sound.widgets();
}

/// A mark now: its time.
pub fn mark() -> Option<i64> {
    lock(&LIVE).as_mut().map(|x| x.session.mark())
}

/// Where it's being made ("lat,lon"), when that's on.
pub fn set_place(place: &str) {
    if let Some(x) = lock(&LIVE).as_mut() {
        x.session.place = place.to_string();
    }
}

/// The name typed while recording.
pub fn set_name(name: &str) {
    if let Some(x) = lock(&LIVE).as_mut() {
        x.session.name = name.to_string();
    }
}

/// Transcription on or off while recording.
pub fn set_transcribing(sound: &dyn Sound, rec: &Mutex<Rec>, on: bool) {
    let (piece, id) = {
        let mut l = lock(&LIVE);
        let Some(x) = l.as_mut() else { return };
        (x.session.set_transcribing(on), x.session.id.clone())
    };
    if let (Some(p), Some(q)) = (piece, queue(&lock(rec).files)) {
        let _ = q.add(now_us(sound), &id, p.start_ms, &p.samples);
        wake_worker();
    }
}

fn finish_mic(sound: &dyn Sound) -> Option<Live> {
    sound.stop_mic();
    let l = lock(&LIVE).take();
    if let Some(dev) = l.as_ref().and_then(|x| x.bluetooth) {
        sound.bluetooth(dev, false);
    }
    sound.hide();
    sound.widgets();
    l
}

/// Saves it: the words to show ("Saved “Recording 4”", "Saved", "That was too short to save.") and the id (None
/// when too short).
pub fn save(sound: &dyn Sound, rec: &Mutex<Rec>, author: &str) -> (String, Option<String>, bool) {
    let Some(l) = finish_mic(sound) else {
        return (String::new(), None, false);
    };
    let typed = !l.session.name.trim().is_empty();
    let early = l.lines.clone();
    let phone = LogicPhone(sound);
    let mut r = lock(rec);
    let word = w("rec_recording_word");
    let saved = l.session.save(&phone, &mut r.lib, &word, author);
    let now = sound.now();
    match saved {
        Ok(Some((recording, last))) => {
            apply(&mut r.lib, &recording.id, &early);
            let _ = r.save(now);
            if let (Some(p), Some(q)) = (last, queue(&r.files)) {
                let _ = q.add(now_us(sound), &recording.id, p.start_ms, &p.samples);
                wake_worker();
            }
            let words = if typed {
                w("rec_saved")
            } else {
                fill("rec_saved_named", &[&recording.name])
            };
            (words, Some(recording.id), !typed)
        }
        Ok(None) => (w("rec_too_short"), None, false),
        Err(_) => (w("rec_trim_failed"), None, false),
    }
}

/// Throws it away (after its question).
pub fn discard(sound: &dyn Sound) {
    if let Some(l) = finish_mic(sound) {
        let id = l.session.id.clone();
        l.session.discard();
        if let Some(q) = QUEUE.get() {
            q.drop_for(&plenty_transcribe::queue::safe_id(&id));
        }
    }
}

/// The phone is nearly full: saved and said (from the screen's timer and the background).
pub fn check_room(sound: &dyn Sound, rec: &Mutex<Rec>) -> Option<String> {
    let full = lock(&LIVE)
        .as_ref()
        .is_some_and(|x| x.session.must_stop(sound.free()));
    if !full {
        return None;
    }
    let (_, id, _) = save(sound, rec, "");
    let name = id
        .and_then(|i| lock(rec).lib.get(&i).map(|r| r.name.clone()))
        .unwrap_or_default();
    let words = fill("rec_saved_full", &[&name]);
    if recorder::settings::flag(&lock(rec).settings, "notify_stopped") {
        sound.stopped_by_itself(&words);
    }
    Some(words)
}

/// Android's events for the recording (a call, another app taking the microphone, the app closing).
pub fn event(sound: &dyn Sound, rec: &Mutex<Rec>, what: &str) {
    match what {
        "call" => pause(sound, rec, Paused::Call),
        "mic-taken" => pause(sound, rec, Paused::MicTaken),
        "call-over" | "mic-free" => {
            let why = lock(&LIVE).as_ref().and_then(|x| x.session.paused());
            if matches!(why, Some(Paused::Call | Paused::MicTaken)) {
                resume(sound, rec);
            }
        }
        "closing" | "mic-failed" if recording() => {
            let (_, id, _) = save(sound, rec, "");
            let name = id
                .and_then(|i| lock(rec).lib.get(&i).map(|r| r.name.clone()))
                .unwrap_or_default();
            if !name.is_empty() && recorder::settings::flag(&lock(rec).settings, "notify_stopped") {
                sound.stopped_by_itself(&fill("rec_saved_stopped", &[&name]));
            }
        }
        _ => {}
    }
    refresh_ui();
}

/// The notification's buttons.
pub fn button(sound: &dyn Sound, rec: &Mutex<Rec>, id: &str) {
    match id {
        "rec-pause" => pause(sound, rec, Paused::ByYou),
        "rec-resume" => resume(sound, rec),
        "rec-mark" => {
            mark();
        }
        "rec-save" => {
            save(sound, rec, "");
        }
        "rec-stop-transcribing" => stop_transcribing_all(),
        _ => {}
    }
    refresh_ui();
}

/// What new recordings are made as on this phone: the settings' spec with the chosen microphone's most, and the
/// microphone (device id, Bluetooth).
pub fn spec_for(sound: &dyn Sound, settings: &recorder::json::Obj) -> (Spec, (i32, bool)) {
    let spec = recorder::settings::spec(settings);
    let want = recorder::json::text_or(settings, "mic", recorder::settings::MIC_AUTO);
    let mics = sound.mics();
    let chosen = mics.iter().find(|(k, _, _, _)| *k == want);
    match chosen {
        Some((kind, id, rate, ch)) => {
            let bt = kind == "bluetooth";
            let (rate, ch) = if bt { (16_000, 1) } else { (*rate, *ch) };
            (
                spec.effective(
                    if rate == 0 { 48_000 } else { rate },
                    if ch == 0 { 2 } else { ch },
                ),
                (*id, bt),
            )
        }
        None => (spec.effective(48_000, 2), (0, false)),
    }
}

// ---------------------------------------------------------------- transcription's worker

static WORKER: OnceLock<Sender<()>> = OnceLock::new();
static STOP_ALL: AtomicBool = AtomicBool::new(false);
static WORKER_STATE: Mutex<Option<Done>> = Mutex::new(None);

/// Wakes the worker (a piece was added).
pub fn wake_worker() {
    if let Some(t) = WORKER.get() {
        let _ = t.send(());
    }
}

/// The last thing the worker hit (no model, a model that won't load), for the screens.
pub fn worker_state() -> Option<Done> {
    lock(&WORKER_STATE).clone()
}

/// Stop transcribing everything waiting (the notification's Stop).
pub fn stop_transcribing_all() {
    STOP_ALL.store(true, Ordering::SeqCst);
    wake_worker();
}

/// Starts the worker once: it waits for pieces and writes them down one by one, the transcript kept after each.
pub fn start_worker(sound: Arc<dyn Sound>, rec: Arc<Mutex<Rec>>, can_transcribe: bool) {
    if WORKER.get().is_some() {
        return;
    }
    let (tx, rx): (Sender<()>, Receiver<()>) = channel();
    if WORKER.set(tx).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let files = lock(&rec).files.clone();
        let threads = recorder::models::threads(sound.cores());
        let Ok(mut t) = Transcriber::new(
            &files,
            DynEngine(if can_transcribe {
                sound.engine()
            } else {
                Box::new(NoEngine)
            }),
            threads,
        ) else {
            return;
        };
        let mut showing = false;
        loop {
            if STOP_ALL.swap(false, Ordering::SeqCst) {
                for j in t.queue.jobs() {
                    Queue::done(&j);
                }
            }
            let (model, on) = {
                let r = lock(&rec);
                (
                    recorder_logic::models::choice(&r.files, &r.store_dir, &r.settings),
                    recorder::settings::flag(&r.settings, "notify_transcribing"),
                )
            };
            let rec2 = rec.clone();
            let known = move |q: &str| {
                known_in(&lock(&rec2).lib, q).or_else(|| {
                    lock(&LIVE)
                        .as_ref()
                        .map(|x| x.session.id.clone())
                        .filter(|id| plenty_transcribe::queue::safe_id(id) == q)
                })
            };
            let left = t.waiting();
            if left > 0 && on && !recording() {
                sound.transcribing(Some(left));
                showing = true;
            }
            let done = t.step(&known, model.as_ref());
            match &done {
                Done::Wrote(id, lines) => {
                    {
                        let mut l = lock(&LIVE);
                        if let Some(x) = l.as_mut().filter(|x| x.session.id == *id) {
                            x.lines = recorder::transcript::append(&x.lines, lines);
                            drop(l);
                            refresh_ui();
                            continue;
                        }
                    }
                    let mut r = lock(&rec);
                    apply(&mut r.lib, id, lines);
                    let now = sound.now();
                    let _ = r.save(now);
                    drop(r);
                    refresh_ui();
                    continue;
                }
                Done::Nothing => continue,
                _ => {}
            }
            *lock(&WORKER_STATE) = Some(done.clone());
            if showing {
                sound.transcribing(None);
                showing = false;
            }
            let _ = rx.recv_timeout(Duration::from_secs(if done == Done::Idle {
                30
            } else {
                120
            }));
        }
    });
}

/// Pieces waiting for a recording.
pub fn pending(files: &Path, id: &str) -> usize {
    queue(files)
        .map(|q| q.pending(&plenty_transcribe::queue::safe_id(id)))
        .unwrap_or(0)
}

/// Transcribe (or Transcribe again) a saved recording: read through and queued, away from the screen.
pub fn transcribe_later(sound: Arc<dyn Sound>, rec: Arc<Mutex<Rec>>, id: String) {
    std::thread::spawn(move || {
        let (path, files) = {
            let r = lock(&rec);
            (r.sound(&id), r.files.clone())
        };
        let Some(path) = path else { return };
        let Ok(mut src) = open_source(sound.as_ref(), &path) else {
            return;
        };
        let Some(q) = queue(&files) else { return };
        q.drop_for(&plenty_transcribe::queue::safe_id(&id));
        let mut rs = plenty_audio::resample::Resampler::new(src.rate(), src.channels(), 16_000);
        let mut cut = plenty_audio::speech::SpeechChunker::default();
        let mut seq = now_us(sound.as_ref());
        while let Ok(Some(pcm)) = src.next_piece() {
            for p in cut.push(&rs.push(&pcm)) {
                seq += 1;
                let _ = q.add(seq, &id, p.start_ms, &p.samples);
            }
            wake_worker();
        }
        if let Some(p) = cut.flush() {
            let _ = q.add(seq + 1, &id, p.start_ms, &p.samples);
        }
        wake_worker();
        refresh_ui();
    });
}

/// Stops transcribing one recording.
pub fn stop_transcribing(files: &Path, id: &str) {
    if let Some(q) = queue(files) {
        q.drop_for(&plenty_transcribe::queue::safe_id(id));
    }
}

// ---------------------------------------------------------------- the player

/// What the player is doing, for the screens.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayView {
    /// The recording loaded ("" for none).
    pub id: String,
    /// Playing (not paused).
    pub playing: bool,
    /// Where it's up to, ms.
    pub at: u64,
    /// Its length, ms.
    pub of: u64,
    /// The speed.
    pub speed: f32,
    /// Skipping silence.
    pub skip: bool,
    /// Fetching it from the server first.
    pub fetching: bool,
    /// It couldn't be played: the words.
    pub problem: String,
}

enum Cmd {
    Load(String, PathBuf, u64, f32, bool, bool),
    Play(bool),
    Seek(u64),
    Speed(f32),
    Skip(bool),
    Stop,
}

static PLAY: Mutex<Option<PlayView>> = Mutex::new(None);
static PLAYER: OnceLock<Sender<Cmd>> = OnceLock::new();

/// The player now.
pub fn play_view() -> PlayView {
    lock(&PLAY).clone().unwrap_or_default()
}

fn set_view(f: impl FnOnce(&mut PlayView)) {
    let mut p = lock(&PLAY);
    let v = p.get_or_insert_with(PlayView::default);
    f(v);
}

/// Opens a sound file to play or read: symphonia, or the phone's decoder (3GP).
pub fn open_source(sound: &dyn Sound, path: &Path) -> Result<Box<dyn Source>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "3gp" && ext != "amr" {
        if let Ok(d) = plenty_audio::decode::Decoder::open(path) {
            return Ok(Box::new(FileSource(d)));
        }
    }
    let (pcm, rate, ch) = sound.decode(path)?;
    Ok(Box::new(MemorySource::new(rate, usize::from(ch), pcm)))
}

fn player_thread(sound: Arc<dyn Sound>, rx: Receiver<Cmd>) {
    let mut player: Option<Player> = None;
    let mut speaker: Option<Box<dyn Speaker>> = None;
    let mut playing = false;
    loop {
        let cmd = if playing {
            rx.try_recv().ok()
        } else {
            rx.recv_timeout(Duration::from_millis(500)).ok()
        };
        match cmd {
            Some(Cmd::Load(id, path, from, speed, skip, go)) => {
                if let Some(s) = &speaker {
                    s.pause();
                }
                speaker = None;
                match open_source(sound.as_ref(), &path) {
                    Ok(src) => {
                        let p = Player::new(src, speed, skip, from);
                        let of = p.length_ms();
                        match sound.speaker(p.rate(), u16::try_from(p.channels()).unwrap_or(1)) {
                            Ok(s) => {
                                speaker = Some(s);
                                set_view(|v| {
                                    *v = PlayView {
                                        id,
                                        playing: go,
                                        at: from,
                                        of,
                                        speed,
                                        skip,
                                        ..PlayView::default()
                                    };
                                });
                                player = Some(p);
                                playing = go;
                                if go {
                                    sound.playing(true);
                                    if let Some(s) = &speaker {
                                        s.start();
                                    }
                                }
                            }
                            Err(e) => set_view(|v| v.problem = e),
                        }
                    }
                    Err(e) => set_view(|v| {
                        v.id = id;
                        v.problem = e;
                    }),
                }
                refresh_ui();
            }
            Some(Cmd::Play(on)) => {
                playing = on && player.is_some();
                if let Some(s) = &speaker {
                    if playing {
                        s.start();
                    } else {
                        s.pause();
                    }
                }
                sound.playing(playing);
                // at the end (played out, or a speed or skip silence change made there) means from the start
                if playing
                    && player.as_ref().is_some_and(|p| {
                        p.ended() || (p.length_ms() > 0 && p.position_ms() + 100 >= p.length_ms())
                    })
                {
                    if let Some(p) = player.as_mut() {
                        p.seek(0);
                    }
                }
                set_view(|v| v.playing = playing);
            }
            Some(Cmd::Seek(ms)) => {
                if let Some(p) = player.as_mut() {
                    p.seek(ms);
                    set_view(|v| v.at = p.position_ms());
                }
            }
            Some(Cmd::Speed(sp)) => {
                if let Some(p) = player.as_mut() {
                    p.set_speed(sp);
                }
                set_view(|v| v.speed = sp);
            }
            Some(Cmd::Skip(on)) => {
                if let Some(p) = player.as_mut() {
                    p.set_skip(on);
                }
                set_view(|v| v.skip = on);
            }
            Some(Cmd::Stop) => {
                if let Some(s) = &speaker {
                    s.pause();
                }
                speaker = None;
                player = None;
                playing = false;
                sound.playing(false);
                *lock(&PLAY) = None;
                refresh_ui();
            }
            None => {}
        }
        if !playing {
            continue;
        }
        let (Some(p), Some(s)) = (player.as_mut(), speaker.as_ref()) else {
            playing = false;
            continue;
        };
        match p.next_sound() {
            Ok(Some(out)) => {
                let mut at = 0;
                while at < out.len() {
                    match s.write(out.get(at..).unwrap_or(&[]), Duration::from_millis(400)) {
                        Ok(0) => break,
                        Ok(n) => at += n,
                        Err(_) => break,
                    }
                }
                let pos = p.position_ms();
                set_view(|v| v.at = pos);
            }
            _ => {
                playing = false;
                std::thread::sleep(Duration::from_millis(250));
                s.pause();
                sound.playing(false);
                let of = p.length_ms();
                set_view(|v| {
                    v.playing = false;
                    v.at = of;
                });
                refresh_ui();
            }
        }
    }
}

fn player(sound: &Arc<dyn Sound>) -> Option<&'static Sender<Cmd>> {
    if PLAYER.get().is_none() {
        let (tx, rx) = channel();
        if PLAYER.set(tx).is_ok() {
            let s = sound.clone();
            std::thread::spawn(move || player_thread(s, rx));
        }
    }
    PLAYER.get()
}

/// Plays a recording from `from` (or toggles it when it's the one loaded).
pub fn play(sound: &Arc<dyn Sound>, id: &str, path: PathBuf, from: u64, speed: f32, skip: bool) {
    let v = play_view();
    let Some(tx) = player(sound) else { return };
    if v.id == id && v.problem.is_empty() {
        let _ = tx.send(Cmd::Play(!v.playing));
        set_view(|x| x.playing = !v.playing);
        return;
    }
    set_view(|x| {
        *x = PlayView {
            id: id.to_string(),
            speed,
            skip,
            ..PlayView::default()
        };
    });
    let _ = tx.send(Cmd::Load(id.to_string(), path, from, speed, skip, true));
}

/// Loads without playing (the recording's screen), at `from`.
pub fn load(sound: &Arc<dyn Sound>, id: &str, path: PathBuf, speed: f32, skip: bool) {
    if play_view().id == id {
        return;
    }
    let Some(tx) = player(sound) else { return };
    let _ = tx.send(Cmd::Load(id.to_string(), path, 0, speed, skip, false));
}

/// Pauses or plays what's loaded.
pub fn toggle(sound: &Arc<dyn Sound>) {
    let v = play_view();
    if let Some(tx) = player(sound) {
        let _ = tx.send(Cmd::Play(!v.playing));
    }
    set_view(|x| x.playing = !v.playing);
}

/// Pauses (headphones unplugged, another app took the sound).
pub fn pause_playing(sound: &Arc<dyn Sound>) {
    if play_view().playing {
        toggle(sound);
    }
}

/// Moves to `ms`.
pub fn seek(sound: &Arc<dyn Sound>, ms: u64) {
    if let Some(tx) = player(sound) {
        let _ = tx.send(Cmd::Seek(ms));
    }
    set_view(|x| x.at = ms);
}

/// A new speed.
pub fn speed(sound: &Arc<dyn Sound>, sp: f32) {
    if let Some(tx) = player(sound) {
        let _ = tx.send(Cmd::Speed(sp));
    }
    set_view(|x| x.speed = sp);
}

/// Skip silence on or off.
pub fn skip(sound: &Arc<dyn Sound>, on: bool) {
    if let Some(tx) = player(sound) {
        let _ = tx.send(Cmd::Skip(on));
    }
    set_view(|x| x.skip = on);
}

/// Stops and unloads (a recording deleted, recording started).
pub fn stop_playing(sound: &Arc<dyn Sound>) {
    if let Some(tx) = player(sound) {
        let _ = tx.send(Cmd::Stop);
    }
    *lock(&PLAY) = None;
}

/// Shows "Fetching from your server…" for a recording only on the server.
pub fn fetching(id: &str, on: bool) {
    set_view(|x| {
        x.id = id.to_string();
        x.fetching = on;
    });
}

// ---------------------------------------------------------------- waveforms

/// A recording's waveform: from the cache (`files/peaks/<id>`), or worked out from the file (away from the screen;
/// `then` hears it on the screen's thread through the hook).
pub fn bars(
    sound: &Arc<dyn Sound>,
    files: &Path,
    id: &str,
    path: Option<PathBuf>,
) -> Option<Vec<u8>> {
    let safe = plenty_transcribe::queue::safe_id(id);
    let cache = files.join(recorder::takeover::PEAKS_DIR).join(&safe);
    if let Ok(b) = std::fs::read(&cache) {
        return Some(b);
    }
    static MAKING: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let path = path?;
    {
        let mut m = lock(&MAKING);
        if m.contains(&safe) {
            return None;
        }
        m.push(safe.clone());
    }
    let s = sound.clone();
    std::thread::spawn(move || {
        if let Ok(mut src) = open_source(s.as_ref(), &path) {
            let mut p = Peaks::new(src.rate(), src.channels());
            while let Ok(Some(pcm)) = src.next_piece() {
                p.push(&pcm);
            }
            if let Some(dir) = cache.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&cache, p.finish());
        }
        lock(&MAKING).retain(|x| *x != safe);
        refresh_ui();
    });
    None
}

/// Forgets a recording's cached waveform (trimmed, deleted).
pub fn forget_bars(files: &Path, id: &str) {
    let _ = std::fs::remove_file(
        files
            .join(recorder::takeover::PEAKS_DIR)
            .join(plenty_transcribe::queue::safe_id(id)),
    );
}

/// How long a sound file plays, seconds (for recovered and added recordings).
pub fn seconds_of(sound: &dyn Sound, path: &Path) -> Option<i64> {
    if let Ok(i) = plenty_audio::decode::info(path) {
        return Some(i64::try_from(i.ms / 1000).unwrap_or(0));
    }
    let (pcm, rate, ch) = sound.decode(path).ok()?;
    Some(
        i64::try_from(pcm.len() as u64 / u64::from(ch.max(1)) / u64::from(rate.max(1)))
            .unwrap_or(0),
    )
}
