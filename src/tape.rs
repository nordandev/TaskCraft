// Made by Nordan
use crate::Result;
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufWriter, Read, Write},
    path::Path,
};

pub const MAX_EVENTS: usize = 120_000;
pub const MAX_MS: u32 = 3_600_000;
pub const FILE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Action {
    Move(i32, i32),
    Relative(i16, i16),
    Absolute(u16, u16),
    Button(u8, bool),
    Scroll(i16, bool),
    Key(u8, bool, bool),
}

impl Action {
    pub fn release(self) -> Option<(Self, bool)> {
        match self {
            Self::Button(n, down) => Some((Self::Button(n, false), down)),
            Self::Key(k, extended, down) => Some((Self::Key(k, extended, false), down)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tape {
    version: u8,
    platform: String,
    pub duration_ms: u32,
    pub events: Vec<(u32, Action)>,
}

fn valid_scroll(delta: i16, wayland: bool) -> bool {
    delta != 0 && delta.unsigned_abs() <= 1200 && (!wayland || delta % 120 == 0)
}

fn current_platform() -> &'static str {
    #[cfg(target_os = "linux")]
    if crate::platform::is_wayland() {
        return "linux-wayland";
    }
    std::env::consts::OS
}

impl Tape {
    pub fn new() -> Self {
        Self {
            version: 1,
            platform: current_platform().into(),
            duration_ms: 0,
            events: Vec::new(),
        }
    }

    pub fn absolute_pointer(&self) -> bool {
        self.platform == "linux-wayland" && self.events
            .iter()
            .any(|e| matches!(e.1, Action::Absolute(..)))
    }

    pub fn validate(&self) -> Result<()> {
        self.validate_for(current_platform())
    }

    fn validate_for(&self, platform: &str) -> Result<()> {
        if self.version != 1 || self.platform != platform {
            return Err("Macro format or desktop session does not match.".into());
        }
        if self.events.is_empty() || self.events.len() > MAX_EVENTS || self.duration_ms > MAX_MS {
            return Err("Invalid recording length.".into());
        }
        let wayland = platform == "linux-wayland";
        let mut last = 0;
        for &(ms, action) in &self.events {
            if ms < last || ms > self.duration_ms {
                return Err("Invalid event time.".into());
            }
            last = ms;
            match action {
                Action::Button(1..=5, _) => (),
                Action::Move(..) | Action::Key(8..=254, _, _) if !wayland => (),
                Action::Relative(..) | Action::Absolute(..) if wayland => (),
                Action::Key(1..=255, false, _) if wayland => (),
                Action::Scroll(delta, _) if valid_scroll(delta, wayland) => (),
                _ => return Err("Invalid input event.".into()),
            }
        }
        Ok(())
    }

    pub fn open(path: &Path, stop: crate::Shortcut) -> Result<Self> {
        let tape = match crate::import::format(path) {
            Some(format) => crate::import::parse(format, &read_bytes(path, FILE_LIMIT)?, stop)?,
            None => load_json(path, FILE_LIMIT)?,
        };
        tape.validate()?;
        Ok(tape)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        self.validate()?;
        if crate::import::format(path).is_some() {
            return Err("Save the macro as a .taskcraft file.".into());
        }
        save_json(path, self)
    }
}

pub fn load_json<T: serde::de::DeserializeOwned>(path: &Path, limit: u64) -> Result<T> {
    Ok(serde_json::from_slice(&read_bytes(path, limit)?)?)
}

fn read_bytes(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let mut options = File::options();
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::libc::O_NONBLOCK);
    }
    let file = options.read(true).open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err("Select a regular file.".into());
    }
    if meta.len() > limit {
        return Err("File too large.".into());
    }
    let mut data = Vec::with_capacity(meta.len() as usize + 1);
    file.take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err("File too large.".into());
    }
    Ok(data)
}

pub fn save_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let temp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid path.")?)?;
    let file = temp.as_file();
    {
        let mut writer = BufWriter::new(file);
        serde_json::to_writer(&mut writer, value)?;
        writer.flush()?;
    }
    if file.metadata()?.len() > FILE_LIMIT {
        return Err("The file exceeds 16 MiB.".into());
    }
    file.sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Tape {
        let mut tape = Tape::new();
        tape.events = vec![
            (
                1,
                if tape.platform == "linux-wayland" {
                    Action::Relative(-3, 5)
                } else {
                    Action::Move(-300, 2048)
                },
            ),
            (2, Action::Button(1, true)),
            (8, Action::Key(65, false, true)),
            (9, Action::Scroll(-120, false)),
        ];
        tape.duration_ms = 25;
        tape
    }

    #[test]
    fn file_limit_includes_the_last_byte() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, [b' '; 4097]).unwrap();
        assert!(read_bytes(&path, 4096).is_err());
        assert_eq!(read_bytes(&path, 4097).unwrap().len(), 4097);
        assert!(read_bytes(dir.path(), 4096).is_err());
    }

    #[test]
    fn oversized_save_preserves_the_previous_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.taskcraft");
        let tape = sample();
        tape.save(&path).unwrap();
        let oversized = "a".repeat(FILE_LIMIT as usize - 1);
        assert!(save_json(&path, &oversized).is_err());
        assert_eq!(
            std::fs::read(path).unwrap(),
            serde_json::to_vec(&tape).unwrap()
        );
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }

    #[test]
    fn file_round_trip_preserves_pauses_and_coordinates() {
        let tape = sample();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.taskcraft");
        tape.save(&path).unwrap();
        let loaded = Tape::open(
            &path,
            crate::Preferences::default().key(crate::Binding::Stop),
        )
        .unwrap();
        assert_eq!(loaded.events, tape.events);
        assert_eq!(loaded.duration_ms, 25);
    }

    #[test]
    fn reject_invalid_times_and_foreign_key_codes() {
        let mut tape = sample();
        tape.events[0].0 = 5;
        assert!(tape.validate().is_err());
        tape.events[0].0 = 1;
        tape.duration_ms = 8;
        assert!(tape.validate().is_err());
        tape.duration_ms = 25;
        tape.platform = "other".into();
        assert!(tape.validate().is_err());
    }

    #[test]
    fn wayland_uses_relative_motion_and_raw_keys() {
        let mut tape = sample();
        tape.platform = "linux-wayland".into();
        tape.events[0].1 = Action::Relative(-1, 2);
        assert!(tape.validate_for("linux-wayland").is_ok());
        assert!(tape.validate_for("linux").is_err());
        assert!(tape.validate_for("windows").is_err());
        for bad in [
            Action::Move(3, 5),
            Action::Key(0, false, true),
            Action::Key(30, true, true),
            Action::Scroll(1, false),
        ] {
            tape.events[0].1 = bad;
            assert!(tape.validate_for("linux-wayland").is_err());
        }
        tape.platform = "linux".into();
        tape.events[0].1 = Action::Relative(-1, 2);
        assert!(tape.validate_for("linux").is_err());
    }

    #[test]
    fn reject_empty_oversized_or_invalid_inputs() {
        assert!(Tape::new().validate().is_err());
        let mut tape = sample();
        tape.events[0].1 = Action::Button(9, true);
        assert!(tape.validate().is_err());
        tape.events = vec![(0, Action::Move(0, 0)); MAX_EVENTS + 1];
        assert!(tape.validate().is_err());
    }
}
