//! Playing a recording (0.20.3's `Player` on Media3, now our own): the file read a piece at a time, skip silence
//! shortening quiet stretches (the file untouched), our own time-stretch keeping the voice's pitch at 0.75× to 2×,
//! and where it's up to in the recording's own time (so the waveform, "12:04 of 42:18", Back 10 seconds and the line
//! playing in the transcript stay right across skipped silence and any speed). The sound goes out through the shell
//! (AAudio); this only makes it.

use std::collections::VecDeque;

use plenty_audio::silence::SkipSilence;
use plenty_audio::stretch::Stretch;
use plenty_audio::{frames_of, ms_of};

/// Where the sound comes from (a file through `plenty_audio::decode`, the phone's decoder for 3GP, or a test's).
pub trait Source: Send {
    /// Samples a second.
    fn rate(&self) -> u32;
    /// Channels.
    fn channels(&self) -> usize;
    /// Its length, ms (0 when unknown).
    fn length_ms(&self) -> u64;
    /// The next piece (channels interleaved), or None at the end.
    fn next_piece(&mut self) -> Result<Option<Vec<i16>>, String>;
    /// Carries on from here.
    fn seek_ms(&mut self, ms: u64) -> Result<(), String>;
}

/// A file read with symphonia (WAV, FLAC, MP3, M4A).
pub struct FileSource(pub plenty_audio::decode::Decoder);

impl Source for FileSource {
    fn rate(&self) -> u32 {
        self.0.rate()
    }
    fn channels(&self) -> usize {
        self.0.channels().max(1)
    }
    fn length_ms(&self) -> u64 {
        self.0.ms().unwrap_or(0)
    }
    fn next_piece(&mut self) -> Result<Option<Vec<i16>>, String> {
        self.0.next_piece().map_err(|e| e.to_string())
    }
    fn seek_ms(&mut self, ms: u64) -> Result<(), String> {
        self.0.seek_ms(ms).map_err(|e| e.to_string())
    }
}

/// Sound already in memory (a 3GP decoded by the phone, or a test's).
pub struct MemorySource {
    /// Samples a second.
    pub rate: u32,
    /// Channels.
    pub channels: usize,
    /// The sound.
    pub samples: Vec<i16>,
    at: usize,
}

impl MemorySource {
    /// Sound in memory.
    pub fn new(rate: u32, channels: usize, samples: Vec<i16>) -> MemorySource {
        MemorySource {
            rate,
            channels: channels.max(1),
            samples,
            at: 0,
        }
    }
}

impl Source for MemorySource {
    fn rate(&self) -> u32 {
        self.rate
    }
    fn channels(&self) -> usize {
        self.channels
    }
    fn length_ms(&self) -> u64 {
        ms_of((self.samples.len() / self.channels) as u64, self.rate)
    }
    fn next_piece(&mut self) -> Result<Option<Vec<i16>>, String> {
        let step = (self.rate as usize / 10).max(1) * self.channels;
        if self.at >= self.samples.len() {
            return Ok(None);
        }
        let end = (self.at + step).min(self.samples.len());
        let piece = self.samples.get(self.at..end).unwrap_or(&[]).to_vec();
        self.at = end;
        Ok(Some(piece))
    }
    fn seek_ms(&mut self, ms: u64) -> Result<(), String> {
        let frame = frames_of(ms, self.rate) as usize;
        self.at = (frame * self.channels).min(self.samples.len());
        Ok(())
    }
}

/// A recording playing.
pub struct Player {
    src: Box<dyn Source>,
    speed: f32,
    skip: bool,
    stretch: Stretch,
    skipper: Option<SkipSilence>,
    /// The recording's frame each piece handed out reaches, with its length (samples), oldest first.
    queued: VecDeque<(usize, u64)>,
    /// The recording's frame the sound handed out has reached.
    at_frame: u64,
    /// The recording's frame read up to.
    read_frame: u64,
    ended: bool,
}

impl Player {
    /// Plays `src` from `from_ms` at `speed` (0.75 to 2), skipping silence or not.
    pub fn new(src: Box<dyn Source>, speed: f32, skip: bool, from_ms: u64) -> Player {
        let mut p = Player {
            stretch: Stretch::new(src.rate(), src.channels(), speed),
            skipper: None,
            src,
            speed,
            skip,
            queued: VecDeque::new(),
            at_frame: 0,
            read_frame: 0,
            ended: false,
        };
        p.seek(from_ms);
        p
    }

    /// Samples a second.
    pub fn rate(&self) -> u32 {
        self.src.rate()
    }

    /// Channels.
    pub fn channels(&self) -> usize {
        self.src.channels()
    }

    /// The recording's length, ms.
    pub fn length_ms(&self) -> u64 {
        self.src.length_ms()
    }

    /// The speed.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Skipping silence.
    pub fn skipping(&self) -> bool {
        self.skip
    }

    /// Where it's up to in the recording, ms (of the sound handed out).
    pub fn position_ms(&self) -> u64 {
        ms_of(self.at_frame, self.src.rate())
    }

    /// Played to the end (and everything handed out).
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// Carries on from `ms`.
    pub fn seek(&mut self, ms: u64) {
        let ms = match self.src.length_ms() {
            0 => ms,
            len => ms.min(len),
        };
        let _ = self.src.seek_ms(ms);
        let frame = frames_of(ms, self.src.rate());
        self.at_frame = frame;
        self.read_frame = frame;
        self.queued.clear();
        self.ended = false;
        self.stretch = Stretch::new(self.src.rate(), self.src.channels(), self.speed);
        self.skipper = self
            .skip
            .then(|| SkipSilence::new(self.src.rate(), self.src.channels(), frame));
    }

    /// Moves by `by_ms` (Back 10 seconds: -10,000), inside the recording.
    pub fn skip_by(&mut self, by_ms: i64) {
        let to = (self.position_ms() as i64 + by_ms).max(0) as u64;
        self.seek(to);
    }

    /// A new speed, carrying on from where it is.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
        let at = self.position_ms();
        self.seek(at);
    }

    /// Skip silence on or off, carrying on from where it is.
    pub fn set_skip(&mut self, on: bool) {
        self.skip = on;
        let at = self.position_ms();
        self.seek(at);
    }

    /// Marks the sound handed out as played (call after the speaker took it).
    fn handed_out(&mut self, samples: usize) {
        let mut left = samples;
        while left > 0 {
            let Some((n, frame)) = self.queued.pop_front() else {
                break;
            };
            self.at_frame = frame;
            if n > left {
                self.queued.push_front((n - left, frame));
                break;
            }
            left -= n;
        }
    }

    /// The next sound to play (channels interleaved), or None at the end. An error when the file can't be read.
    pub fn next_sound(&mut self) -> Result<Option<Vec<i16>>, String> {
        loop {
            if self.ended {
                return Ok(None);
            }
            let ch = self.src.channels() as u64;
            let (out, end_frame) = match self.src.next_piece()? {
                Some(pcm) => {
                    self.read_frame += pcm.len() as u64 / ch.max(1);
                    let to_stretch: Vec<i16> = match &mut self.skipper {
                        Some(s) => s.push(&pcm).into_iter().flat_map(|p| p.samples).collect(),
                        None => pcm,
                    };
                    (self.stretch.push(&to_stretch), self.read_frame)
                }
                None => {
                    let mut tail: Vec<i16> = match &mut self.skipper {
                        Some(s) => s.flush().into_iter().flat_map(|p| p.samples).collect(),
                        None => Vec::new(),
                    };
                    tail = self.stretch.push(&tail);
                    tail.extend(self.stretch.flush());
                    self.ended = true;
                    (tail, self.read_frame)
                }
            };
            if out.is_empty() {
                if self.ended {
                    self.at_frame = end_frame;
                    return Ok(None);
                }
                continue;
            }
            self.queued.push_back((out.len(), end_frame));
            let n = out.len();
            self.handed_out(n);
            return Ok(Some(out));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 16_000;

    fn tone(frames: usize) -> Vec<i16> {
        (0..frames)
            .map(|i| {
                ((i as f64 * 220.0 * 2.0 * std::f64::consts::PI / f64::from(RATE)).sin() * 9000.0)
                    as i16
            })
            .collect()
    }

    /// One second of voice, two of quiet, one of voice.
    fn talk() -> Vec<i16> {
        let mut s = tone(RATE as usize);
        s.extend(vec![0i16; 2 * RATE as usize]);
        s.extend(tone(RATE as usize));
        s
    }

    fn play_all(p: &mut Player) -> usize {
        let mut n = 0;
        while let Some(out) = p.next_sound().unwrap() {
            n += out.len();
        }
        n
    }

    #[test]
    fn plays_through_at_each_speed_and_ends_at_the_end() {
        for speed in [0.75f32, 1.0, 1.5, 2.0] {
            let mut p = Player::new(
                Box::new(MemorySource::new(RATE, 1, talk())),
                speed,
                false,
                0,
            );
            assert_eq!(p.length_ms(), 4000);
            let n = play_all(&mut p);
            let want = 4.0 * f64::from(RATE) / f64::from(speed);
            assert!(
                (n as f64 - want).abs() < want * 0.05,
                "{speed}×: {n} samples, about {want} wanted"
            );
            assert!(p.ended());
            assert_eq!(p.position_ms(), 4000);
        }
    }

    #[test]
    fn skipping_silence_shortens_the_quiet_but_the_time_stays_the_recordings() {
        let mut p = Player::new(Box::new(MemorySource::new(RATE, 1, talk())), 1.0, true, 0);
        let mut n = 0;
        let mut seen_past_quiet = false;
        while let Some(out) = p.next_sound().unwrap() {
            n += out.len();
            if p.position_ms() > 3000 {
                seen_past_quiet = true;
                // past the quiet while far less than three seconds of sound came out
                assert!(n < 2 * RATE as usize + RATE as usize / 2, "{n}");
            }
        }
        assert!(seen_past_quiet);
        assert!(
            n < 3 * RATE as usize,
            "two seconds of quiet mostly gone: {n}"
        );
        assert_eq!(p.position_ms(), 4000);
    }

    #[test]
    fn seeking_back_ten_seconds_and_changing_speed_carry_on_from_there() {
        let mut long = Vec::new();
        for _ in 0..8 {
            long.extend(talk());
        }
        let mut p = Player::new(
            Box::new(MemorySource::new(RATE, 1, long)),
            1.0,
            false,
            20_000,
        );
        assert_eq!(p.position_ms(), 20_000);
        for _ in 0..30 {
            p.next_sound().unwrap();
        }
        let at = p.position_ms();
        assert!(at > 20_000 && at < 24_000, "{at}");
        p.skip_by(-10_000);
        assert_eq!(p.position_ms(), at - 10_000);
        p.set_speed(2.0);
        assert_eq!(p.position_ms(), at - 10_000);
        assert_eq!(p.speed(), 2.0);
        p.skip_by(-100_000);
        assert_eq!(p.position_ms(), 0);
        p.seek(99_999_999);
        assert_eq!(p.position_ms(), 32_000);
        assert!(play_all(&mut p) < 1000, "only what the stretch held back");
    }
}
