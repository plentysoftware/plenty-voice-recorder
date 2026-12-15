//! Transcription's worker on the queue (0.20.3's `Transcriber`): pieces wait on disk (`files/transcribe/`, 0.20.3's
//! names, so pieces left by 0.20.3 carry on), one worker writes them down in order with the model loaded once, and
//! each piece's lines land in its recording's transcript in the recording's own time. Transcribe (or Transcribe
//! again) on a saved recording reads it through, turns it into 16 kHz mono and cuts it at pauses into the queue.
//! Stop transcribing drops a recording's waiting pieces.

use std::path::Path;

use plenty_audio::resample::Resampler;
use plenty_audio::speech::{Piece, SpeechChunker};
use plenty_transcribe::queue::{safe_id, Queue};
use plenty_transcribe::runner::{Engine, ModelChoice, Runner, Step};
use recorder::library::Library;
use recorder::transcript::{clean, Line};

use crate::player::Source;

/// What a step meant for the screens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// Nothing waits.
    Idle,
    /// Pieces wait but there's no model (Settings › Transcription says so).
    NoModel,
    /// The model wouldn't load: its words.
    WontLoad(String),
    /// A piece of this recording was written down: its lines, for [`apply`].
    Wrote(String, Vec<Line>),
    /// A piece was dropped (its recording is gone) or stopped part of the way.
    Nothing,
}

/// The worker.
pub struct Transcriber<E: Engine> {
    /// The queue on disk.
    pub queue: std::sync::Arc<Queue>,
    runner: Runner<E>,
}

/// The recording a queue id is (queue ids are the recording's id made safe for a file name).
fn recording_of<'a>(lib: &'a Library, qid: &str) -> Option<&'a str> {
    lib.all()
        .into_iter()
        .find(|r| safe_id(&r.id) == qid)
        .map(|r| r.id.as_str())
}

impl<E: Engine> Transcriber<E> {
    /// The worker over the queue in `files/transcribe`, with `threads` for the model (cores − 1, 1 to 4).
    pub fn new(files: &Path, engine: E, threads: usize) -> std::io::Result<Transcriber<E>> {
        Ok(Transcriber {
            queue: std::sync::Arc::new(Queue::new(&files.join(plenty_transcribe::queue::DIR))?),
            runner: Runner::new(engine, i32::try_from(threads).unwrap_or(1)),
        })
    }

    /// A piece from a recording being made.
    pub fn add(&self, now_us: u64, id: &str, piece: &Piece) -> std::io::Result<()> {
        self.queue
            .add(now_us, id, piece.start_ms, &piece.samples)
            .map(|_| ())
    }

    /// Queues a whole saved recording (Transcribe; Transcribe again clears its transcript first). Gives back the
    /// pieces queued.
    pub fn queue_recording(
        &self,
        src: &mut dyn Source,
        id: &str,
        now_us: u64,
    ) -> Result<usize, String> {
        self.queue.drop_for(&safe_id(id));
        let mut rs = Resampler::new(src.rate(), src.channels(), 16_000);
        let mut cut = SpeechChunker::default();
        let mut n = 0;
        let mut seq = now_us;
        let mut put = |p: &Piece, n: &mut usize| -> Result<(), String> {
            seq += 1;
            self.queue
                .add(seq, id, p.start_ms, &p.samples)
                .map_err(|e| e.to_string())?;
            *n += 1;
            Ok(())
        };
        while let Some(pcm) = src.next_piece()? {
            for p in cut.push(&rs.push(&pcm)) {
                put(&p, &mut n)?;
            }
        }
        if let Some(p) = cut.flush() {
            put(&p, &mut n)?;
        }
        Ok(n)
    }

    /// Pieces of a recording still to write down.
    pub fn pending(&self, id: &str) -> usize {
        self.queue.pending(&safe_id(id))
    }

    /// Pieces waiting in all.
    pub fn waiting(&self) -> usize {
        self.queue.jobs().len()
    }

    /// Stop transcribing a recording: its waiting pieces go, and the piece being read stops.
    pub fn stop(&self, id: &str) {
        self.queue.drop_for(&safe_id(id));
        self.runner
            .stop_flag()
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// The model changed or was deleted.
    pub fn model_changed(&mut self) {
        self.runner.model_changed();
    }

    /// Does the next piece (`known` says whether a recording is still there, by its id). The library isn't held
    /// while the model reads: the lines come back for [`apply`].
    pub fn step(
        &mut self,
        known: &dyn Fn(&str) -> Option<String>,
        model: Option<&ModelChoice>,
    ) -> Done {
        let k = |qid: &str| known(qid).is_some();
        match self.runner.step(&self.queue, model, &k) {
            Step::Idle => Done::Idle,
            Step::NoModel => Done::NoModel,
            Step::WontLoad(e) => Done::WontLoad(e),
            Step::Dropped(_) | Step::Stopped => Done::Nothing,
            Step::Lines(qid, segments) => {
                let Some(id) = known(&qid) else {
                    return Done::Nothing;
                };
                let lines: Vec<Line> = segments
                    .into_iter()
                    .filter_map(|s| {
                        let text = clean(&s.text);
                        (!text.is_empty())
                            .then(|| Line::new(s.start_ms as i64, s.end_ms as i64, &text))
                    })
                    .collect();
                Done::Wrote(id, lines)
            }
        }
    }
}

/// The recording a queue id is, in `lib`.
pub fn known_in(lib: &Library, qid: &str) -> Option<String> {
    recording_of(lib, qid).map(str::to_string)
}

/// Puts a piece's lines into its recording's transcript.
pub fn apply(lib: &mut Library, id: &str, lines: &[Line]) {
    if !lines.is_empty() {
        lib.add_lines(id, lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::MemorySource;
    use plenty_transcribe::runner::{Options, Segment};
    use recorder::recording::Recording;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    struct Says(&'static str);
    impl Engine for Says {
        fn load(&mut self, model: &Path) -> Result<(), String> {
            if model.ends_with("bad.bin") {
                Err("won't".into())
            } else {
                Ok(())
            }
        }
        fn transcribe(
            &mut self,
            samples: &[f32],
            _o: &Options,
            _s: Arc<AtomicBool>,
        ) -> Result<Vec<Segment>, String> {
            Ok(vec![Segment {
                start_ms: 0,
                end_ms: (samples.len() / 16) as u64,
                text: format!(" {} ", self.0),
            }])
        }
    }

    fn talk(seconds: usize) -> Vec<i16> {
        // speech-like: a tone that comes and goes, with pauses
        (0..44_100 * seconds)
            .map(|i| {
                let on = (i / 22_050) % 3 != 2;
                if on {
                    ((i as f64 * 0.05).sin() * 8000.0) as i16
                } else {
                    0
                }
            })
            .collect()
    }

    #[test]
    fn a_saved_recording_is_cut_queued_and_written_down_in_its_own_time() {
        let d = tempfile::tempdir().unwrap();
        let mut t = Transcriber::new(d.path(), Says("So the plan is"), 2).unwrap();
        let mut lib = Library::new();
        lib.put(Recording::new("a-1", "Talk", "a-1.wav", "wav", 40, 9, 10));
        let mut src = MemorySource::new(44_100, 1, talk(40));
        let n = t.queue_recording(&mut src, "a-1", 1).unwrap();
        assert!(n >= 2, "{n} pieces");
        assert_eq!(t.pending("a-1"), n);
        assert_eq!(t.step(&|q| known_in(&lib, q), None), Done::NoModel);
        let model = ModelChoice {
            file: d.path().join("english-74.bin"),
            quick: true,
        };
        let mut wrote = 0;
        loop {
            match t.step(&|q| known_in(&lib, q), Some(&model)) {
                Done::Wrote(id, lines) => {
                    assert_eq!(id, "a-1");
                    apply(&mut lib, &id, &lines);
                    wrote += 1;
                }
                Done::Idle => break,
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(wrote, n);
        let lines = &lib.get("a-1").unwrap().transcript;
        assert_eq!(lines.len(), n);
        assert_eq!(lines[0].text, "So the plan is");
        assert!(
            lines[1].start > 0,
            "later pieces start later in the recording"
        );
        assert_eq!(t.waiting(), 0);
    }

    #[test]
    fn stopping_and_deleting_drop_the_pieces() {
        let d = tempfile::tempdir().unwrap();
        let mut t = Transcriber::new(d.path(), Says("x"), 1).unwrap();
        let mut lib = Library::new();
        let mut src = MemorySource::new(44_100, 1, talk(30));
        let n = t.queue_recording(&mut src, "gone", 1).unwrap();
        assert!(n > 0);
        let model = ModelChoice {
            file: d.path().join("m.bin"),
            quick: false,
        };
        assert_eq!(
            t.step(&|q| known_in(&lib, q), Some(&model)),
            Done::Nothing,
            "its recording isn't there"
        );
        assert_eq!(t.waiting(), n - 1);
        t.stop("gone");
        assert_eq!(t.waiting(), 0);
        let bad = ModelChoice {
            file: d.path().join("bad.bin"),
            quick: false,
        };
        lib.put(Recording::new("b", "B", "b.wav", "wav", 30, 9, 10));
        let mut src = MemorySource::new(44_100, 1, talk(30));
        t.queue_recording(&mut src, "b", 5).unwrap();
        assert_eq!(
            t.step(&|q| known_in(&lib, q), Some(&bad)),
            Done::WontLoad("won't".into())
        );
    }
}
