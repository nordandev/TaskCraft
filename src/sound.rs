// Made by Nordan
use std::sync::{OnceLock, mpsc};

pub enum Cue {
    RecordStart,
    RecordEnd,
    PlayStart,
    PlayEnd,
    Cancel,
}

impl Cue {
    fn wav(self) -> &'static [u8] {
        match self {
            Self::RecordStart => include_bytes!("../assets/sounds/record-start.wav"),
            Self::RecordEnd => include_bytes!("../assets/sounds/record-end.wav"),
            Self::PlayStart => include_bytes!("../assets/sounds/play-start.wav"),
            Self::PlayEnd => include_bytes!("../assets/sounds/play-end.wav"),
            Self::Cancel => include_bytes!("../assets/sounds/cancel.wav"),
        }
    }
}

pub struct Sounds(Option<&'static mpsc::SyncSender<Cue>>);

impl Sounds {
    pub fn new(enabled: bool) -> Self {
        static PLAYER: OnceLock<mpsc::SyncSender<Cue>> = OnceLock::new();
        Self(enabled.then(|| {
            PLAYER.get_or_init(|| {
                // A short macro can finish before its start cue ends. Keep both in order.
                let (tx, rx) = mpsc::sync_channel::<Cue>(2);
                let _ = std::thread::Builder::new().spawn(move || {
                    for cue in rx {
                        let _ = play_wav(cue.wav());
                    }
                });
                tx
            })
        }))
    }

    pub fn play(&self, cue: Cue) {
        if let Some(tx) = self.0 {
            // An unavailable or busy audio device must never stall a macro.
            let _ = tx.try_send(cue);
        }
    }
}

#[cfg(windows)]
fn play_wav(wav: &'static [u8]) -> bool {
    use windows_sys::Win32::Media::Audio::{PlaySoundA, SND_MEMORY, SND_NODEFAULT, SND_SYNC};
    // SND_MEMORY reads the embedded RIFF data. The buffer outlives the synchronous call.
    unsafe {
        PlaySoundA(
            wav.as_ptr(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_SYNC | SND_NODEFAULT,
        ) != 0
    }
}

#[cfg(target_os = "linux")]
fn play_wav(wav: &'static [u8]) -> alsa::Result<()> {
    use alsa::pcm::{Access, Format, HwParams, PCM};
    use alsa::{Direction, ValueOr};

    let pcm = PCM::new("default", Direction::Playback, false)?;
    let params = HwParams::any(&pcm)?;
    params.set_access(Access::RWInterleaved)?;
    params.set_format(Format::S16LE)?;
    params.set_channels(1)?;
    params.set_rate(24_000, ValueOr::Nearest)?;
    params.set_buffer_time_near(60_000, ValueOr::Nearest)?;
    pcm.hw_params(&params)?;
    let io = pcm.io_bytes();
    let mut samples = &wav[44..];
    while !samples.is_empty() {
        let written = io.writei(samples)?;
        if written == 0 {
            break;
        }
        samples = &samples[written * 2..];
    }
    pcm.drain()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_cues_are_short_mono_pcm_with_silent_edges() {
        for cue in [
            Cue::RecordStart,
            Cue::RecordEnd,
            Cue::PlayStart,
            Cue::PlayEnd,
            Cue::Cancel,
        ] {
            let wav = cue.wav();
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            assert_eq!(&wav[16..24], &[16, 0, 0, 0, 1, 0, 1, 0]);
            assert_eq!(&wav[24..28], &24_000u32.to_le_bytes());
            assert_eq!(&wav[32..36], &[2, 0, 16, 0]);
            assert_eq!(&wav[36..40], b"data");
            assert_eq!(&wav[40..44], &((wav.len() - 44) as u32).to_le_bytes());
            assert!(wav.len() < 24_044 && wav.len().is_multiple_of(2));
            assert_eq!(&wav[44..46], &[0, 0]);
            assert_eq!(&wav[wav.len() - 2..], &[0, 0]);
            assert!(wav[44..].iter().any(|&v| v != 0));
        }
    }
}
