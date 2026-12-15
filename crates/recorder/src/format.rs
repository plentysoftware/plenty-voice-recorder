//! The kinds of sound file the app records (0.20.3's facts): M4A is the default (small, plays everywhere), WAV and
//! FLAC keep every bit of the sound (FLAC at about half WAV's size), MP3 plays on anything ever made, and 3GP
//! (AMR-WB) is the smallest, made for voice. A [`Spec`] is what one recording is made with, and
//! [`Spec::effective`] what's really used once the microphone has had its say.

/// A format the app records in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// AAC in an MP4 (`.m4a`): the default.
    M4a,
    /// 16-bit PCM (`.wav`).
    Wav,
    /// Lossless (`.flac`), our own encoder.
    Flac,
    /// MP3 with LAME (`.mp3`).
    Mp3,
    /// AMR-WB in a 3GPP file (`.3gp`), always 16 kHz mono.
    ThreeGp,
}

/// Every format, in the picker's order.
pub const ALL: [Format; 5] = [
    Format::M4a,
    Format::Wav,
    Format::Flac,
    Format::Mp3,
    Format::ThreeGp,
];

/// The sample rates offered, in Hz.
pub const RATES: [u32; 6] = [8_000, 16_000, 22_050, 32_000, 44_100, 48_000];
/// New recordings' rate unless changed.
pub const DEFAULT_RATE: u32 = 44_100;

impl Format {
    /// Its id in settings and records (`"m4a"`, `"3gp"`…).
    pub fn id(self) -> &'static str {
        match self {
            Format::M4a => "m4a",
            Format::Wav => "wav",
            Format::Flac => "flac",
            Format::Mp3 => "mp3",
            Format::ThreeGp => "3gp",
        }
    }

    /// Its file ending (the same as its id).
    pub fn ext(self) -> &'static str {
        self.id()
    }

    /// Its type for sharing and the server.
    pub fn mime(self) -> &'static str {
        match self {
            Format::M4a => "audio/mp4",
            Format::Wav => "audio/wav",
            Format::Flac => "audio/flac",
            Format::Mp3 => "audio/mpeg",
            Format::ThreeGp => "audio/3gpp",
        }
    }

    /// Its name on screen.
    pub fn label(self) -> &'static str {
        match self {
            Format::M4a => "M4A",
            Format::Wav => "WAV",
            Format::Flac => "FLAC",
            Format::Mp3 => "MP3",
            Format::ThreeGp => "3GP",
        }
    }

    /// The format with this id, or M4A (0.20.3's `RecFormat.of`).
    pub fn of(id: &str) -> Format {
        Format::known(id).unwrap_or(Format::M4a)
    }

    /// The format with exactly this id, if any.
    pub fn known(id: &str) -> Option<Format> {
        ALL.iter().copied().find(|f| f.id() == id)
    }

    /// The format a file is, from its ending (an imported or older recording's details), if one of ours.
    pub fn of_ext(ext: &str) -> Option<Format> {
        match ext.to_ascii_lowercase().as_str() {
            "m4a" | "mp4" | "aac" => Some(Format::M4a),
            "wav" => Some(Format::Wav),
            "flac" => Some(Format::Flac),
            "mp3" => Some(Format::Mp3),
            "3gp" | "amr" => Some(Format::ThreeGp),
            _ => None,
        }
    }

    /// Whether the quality choice means anything (WAV and FLAC keep everything; 3GP is fixed).
    pub fn has_quality(self) -> bool {
        matches!(self, Format::M4a | Format::Mp3)
    }

    /// Whether the sample rate and channels can be chosen (3GP is always 16 kHz mono).
    pub fn has_rate(self) -> bool {
        self != Format::ThreeGp
    }

    /// Whether the app writes the file itself in Rust (WAV, FLAC, MP3), rather than the phone's encoder (M4A, 3GP).
    pub fn written_in_rust(self) -> bool {
        matches!(self, Format::Wav | Format::Flac | Format::Mp3)
    }

    /// Whether a file cut short (the app closed mid-recording) still plays up to a few seconds before.
    pub fn survives_a_crash(self) -> bool {
        self.written_in_rust()
    }
}

/// Quality for M4A and MP3: `high` or `standard` (half the size).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    /// 128 kbps (M4A and MP3, mono).
    High,
    /// 64 kbps.
    Standard,
}

impl Quality {
    /// Its id in settings.
    pub fn id(self) -> &'static str {
        match self {
            Quality::High => "high",
            Quality::Standard => "standard",
        }
    }

    /// From settings: anything but `standard` is high (0.20.3's default).
    pub fn of(id: &str) -> Quality {
        if id == "standard" {
            Quality::Standard
        } else {
            Quality::High
        }
    }
}

/// What one recording is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    /// The format.
    pub format: Format,
    /// Samples a second.
    pub rate: u32,
    /// 1 (mono) or 2 (stereo).
    pub channels: u16,
    /// M4A and MP3 only.
    pub quality: Quality,
}

impl Default for Spec {
    fn default() -> Self {
        Spec {
            format: Format::M4a,
            rate: DEFAULT_RATE,
            channels: 1,
            quality: Quality::High,
        }
    }
}

impl Spec {
    /// What's really used: 3GP is always 16 kHz mono; otherwise the nearest offered rate at or under both the wish
    /// and the microphone's most (a Bluetooth headset: 16 kHz mono), and at most the channels it has.
    pub fn effective(self, max_rate: u32, max_channels: u16) -> Spec {
        match self.format {
            Format::ThreeGp => Spec {
                rate: 16_000,
                channels: 1,
                ..self
            },
            _ => {
                let top = self.rate.min(max_rate);
                let rate = RATES
                    .iter()
                    .copied()
                    .rfind(|r| *r <= top)
                    .unwrap_or(RATES[0]);
                Spec {
                    rate,
                    channels: self.channels.clamp(1, max_channels.max(1)),
                    ..self
                }
            }
        }
    }

    /// Bits a second, kept within what each encoder takes at low rates (0.20.3's table).
    pub fn bitrate(self) -> u32 {
        let rate = self.rate;
        let ch = u32::from(self.channels);
        let high = self.quality == Quality::High;
        match self.format {
            Format::M4a => {
                let want = if high { 128_000 } else { 64_000 };
                let stereo = if ch == 2 { want * 3 / 2 } else { want };
                // AAC needs at most about 6 bits a sample a channel
                stereo
                    .min(rate.saturating_mul(ch).saturating_mul(6))
                    .max(16_000)
            }
            Format::Mp3 => {
                let want = match (ch == 2, high) {
                    (true, true) => 192_000,
                    (true, false) => 128_000,
                    (false, true) => 128_000,
                    (false, false) => 64_000,
                };
                // MPEG-2 and 2.5 (under 32 kHz) top out at 160 kbps, and 8 kHz at 64
                let top = if rate >= 32_000 {
                    320_000
                } else if rate >= 16_000 {
                    160_000
                } else {
                    64_000
                };
                want.min(top)
            }
            Format::ThreeGp => 23_850,
            Format::Wav => rate * ch * 16,
            Format::Flac => rate * ch * 16 * 55 / 100,
        }
    }

    /// What a recording's details keep as its bit rate: 0 for WAV and FLAC (it's the file's own), else [`bitrate`].
    ///
    /// [`bitrate`]: Spec::bitrate
    pub fn kept_bitrate(self) -> u32 {
        match self.format {
            Format::Wav | Format::Flac => 0,
            _ => self.bitrate(),
        }
    }

    /// About how many bytes a minute takes.
    pub fn bytes_per_minute(self) -> u64 {
        u64::from(self.bitrate()) * 60 / 8
    }

    /// The room needed to start recording (0.20.3: 10 MB, or three minutes' worth if more).
    pub fn room_to_start(self) -> u64 {
        ROOM_TO_START.max(self.bytes_per_minute() * 3)
    }

    /// The room kept free while recording: it stops and saves below this (3 MB, or half a minute's worth).
    pub fn room_to_keep(self) -> u64 {
        ROOM_TO_KEEP.max(self.bytes_per_minute() / 2)
    }

    /// "M4A · 44.1 kHz · Mono".
    pub fn describe(self, mono: &str, stereo: &str) -> String {
        format!(
            "{} · {} · {}",
            self.format.label(),
            khz(self.rate),
            if self.channels == 2 { stereo } else { mono }
        )
    }

    /// The spec trimming or cutting writes a recording again with: its own format, standard quality when it was
    /// made at 96 kbps or less (0.20.3's `TrimActivity`).
    pub fn for_editing(format: Format, bitrate: u32) -> Spec {
        Spec {
            format,
            quality: if (1..=96_000).contains(&bitrate) {
                Quality::Standard
            } else {
                Quality::High
            },
            ..Spec::default()
        }
    }
}

/// The least room needed to start recording.
pub const ROOM_TO_START: u64 = 10 * 1024 * 1024;
/// The least room kept free while recording.
pub const ROOM_TO_KEEP: u64 = 3 * 1024 * 1024;
/// A recording's file stops here and is saved (under the 4 GB a file can be on the server).
pub const MAX_FILE: u64 = 3_900_000_000;

/// 44100 → "44.1 kHz", 16000 → "16 kHz", 22050 → "22.05 kHz".
pub fn khz(rate: u32) -> String {
    let whole = rate / 1000;
    let rest = rate % 1000;
    if rest == 0 {
        return format!("{whole} kHz");
    }
    // two places, trailing noughts dropped (0.20.3's "%.2f" then trimmed)
    let hundredths = (rest + 5) / 10;
    let (whole, hundredths) = if hundredths >= 100 {
        (whole + 1, 0)
    } else {
        (whole, hundredths)
    };
    let mut frac = format!("{hundredths:02}");
    while frac.ends_with('0') {
        frac.pop();
    }
    if frac.is_empty() {
        format!("{whole} kHz")
    } else {
        format!("{whole}.{frac} kHz")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(format: Format, rate: u32, channels: u16) -> Spec {
        Spec {
            format,
            rate,
            channels,
            ..Spec::default()
        }
    }

    // 0.20.3's AudioTest.formatsAndRates, the same inputs and answers
    #[test]
    fn formats_and_rates() {
        assert_eq!(
            spec(Format::ThreeGp, 48_000, 2).effective(48_000, 2),
            spec(Format::ThreeGp, 16_000, 1)
        );
        assert_eq!(
            spec(Format::M4a, 48_000, 2).effective(16_000, 1),
            spec(Format::M4a, 16_000, 1)
        );
        assert_eq!(spec(Format::Mp3, 8_000, 2).bitrate(), 64_000);
        assert_eq!(spec(Format::M4a, 8_000, 1).bitrate(), 48_000);
        assert_eq!(spec(Format::M4a, 44_100, 2).bitrate(), 192_000);
        assert_eq!(khz(44_100), "44.1 kHz");
        assert_eq!(khz(22_050), "22.05 kHz");
        assert_eq!(khz(8_000), "8 kHz");
        assert_eq!(Format::of("nope"), Format::M4a);
        assert_eq!(Format::of_ext("FLAC"), Some(Format::Flac));
        assert_eq!(
            Spec::default().describe("Mono", "Stereo"),
            "M4A · 44.1 kHz · Mono"
        );
    }

    #[test]
    fn rates_snap_down_to_one_offered() {
        assert_eq!(
            spec(Format::Wav, 44_100, 2).effective(40_000, 2).rate,
            32_000
        );
        assert_eq!(spec(Format::Wav, 1_000, 1).effective(48_000, 2).rate, 8_000);
        assert_eq!(
            spec(Format::Flac, 48_000, 2).effective(48_000, 1).channels,
            1
        );
    }

    #[test]
    fn mp3_and_m4a_bit_rates_follow_the_table() {
        let mut s = spec(Format::Mp3, 44_100, 1);
        assert_eq!(s.bitrate(), 128_000);
        s.quality = Quality::Standard;
        assert_eq!(s.bitrate(), 64_000);
        assert_eq!(spec(Format::Mp3, 44_100, 2).bitrate(), 192_000);
        assert_eq!(spec(Format::Mp3, 22_050, 2).bitrate(), 160_000);
        assert_eq!(spec(Format::M4a, 16_000, 1).bitrate(), 96_000);
        assert_eq!(spec(Format::ThreeGp, 16_000, 1).bitrate(), 23_850);
        assert_eq!(spec(Format::Wav, 48_000, 2).bitrate(), 1_536_000);
        assert_eq!(spec(Format::Wav, 48_000, 2).kept_bitrate(), 0);
        assert_eq!(spec(Format::M4a, 44_100, 1).kept_bitrate(), 128_000);
        assert_eq!(spec(Format::M4a, 44_100, 1).bytes_per_minute(), 960_000);
        assert_eq!(spec(Format::M4a, 44_100, 1).room_to_start(), ROOM_TO_START);
        assert_eq!(
            spec(Format::Wav, 48_000, 2).room_to_start(),
            1_536_000 * 60 / 8 * 3
        );
    }

    #[test]
    fn editing_keeps_the_quality_it_was_made_at() {
        assert_eq!(
            Spec::for_editing(Format::M4a, 64_000).quality,
            Quality::Standard
        );
        assert_eq!(
            Spec::for_editing(Format::M4a, 128_000).quality,
            Quality::High
        );
        assert_eq!(Spec::for_editing(Format::Wav, 0).quality, Quality::High);
        assert_eq!(Quality::of("standard"), Quality::Standard);
        assert_eq!(Quality::of("odd"), Quality::High);
        assert!(Format::Mp3.survives_a_crash() && !Format::M4a.survives_a_crash());
        assert!(!Format::ThreeGp.has_rate() && Format::Mp3.has_quality());
        assert_eq!(Format::known("3gp"), Some(Format::ThreeGp));
        assert_eq!(Format::of_ext("amr"), Some(Format::ThreeGp));
        assert_eq!(Format::of_ext("ogg"), None);
        assert_eq!(khz(11_025), "11.03 kHz");
        assert_eq!(khz(32_000), "32 kHz");
    }
}
