// Made by Nordan
mod keys;
#[cfg(target_os = "linux")]
pub(crate) use keys::evdev;
mod script;
#[cfg(test)]
mod tests;

use crate::{
    Result,
    tape::{Action, MAX_EVENTS, MAX_MS, Tape},
};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Format {
    TinyTask,
    AutoHotkey,
    Jitbit,
}

pub fn format(path: &Path) -> Option<Format> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "rec" => Some(Format::TinyTask),
        "ahk" => Some(Format::AutoHotkey),
        "mcr" => Some(Format::Jitbit),
        _ => None,
    }
}

pub fn parse(format: Format, data: &[u8], stop: crate::Shortcut) -> Result<Tape> {
    let mut out = Builder {
        tape: Tape::new(),
        stop,
        #[cfg(windows)]
        wayland: false,
        #[cfg(target_os = "linux")]
        wayland: crate::platform::is_wayland(),
    };
    match format {
        Format::TinyTask => out.rec(data)?,
        _ => out.script(format, data)?,
    }
    Ok(out.tape)
}

struct Builder {
    stop: crate::Shortcut,
    tape: Tape,
    wayland: bool,
}

impl Builder {
    fn repeat_pair(&mut self, count: u32, action: impl Fn(bool) -> Action) -> Result<()> {
        let count = count as usize;
        if count > (MAX_EVENTS - self.tape.events.len()) / 2 {
            return Err("Too many events.".into());
        }
        let ms = self.tape.duration_ms;
        let pair = [(ms, action(true)), (ms, action(false))];
        self.tape.events.reserve(count * 2);
        for _ in 0..count {
            self.tape.events.extend_from_slice(&pair);
        }
        Ok(())
    }

    fn emit(&mut self, action: Action) -> Result<()> {
        if self.tape.events.len() >= MAX_EVENTS {
            return Err("Too many events.".into());
        }
        self.tape.events.push((self.tape.duration_ms, action));
        Ok(())
    }

    fn delay(&mut self, ms: u32) -> Result<()> {
        if ms > MAX_MS - self.tape.duration_ms {
            return Err("Macro exceeds one hour.".into());
        }
        self.tape.duration_ms += ms;
        Ok(())
    }

    fn position(&mut self, x: i32, y: i32) -> Result<()> {
        if self.wayland {
            return Err("Screen coordinates need X11 or Windows.".into());
        }
        self.emit(Action::Move(x, y))
    }

    // TinyTask stores a sequence of 32-bit Windows EVENTMSG records.
    fn rec(&mut self, bytes: &[u8]) -> Result<()> {
        if bytes.is_empty() || !bytes.len().is_multiple_of(20) || bytes.len() / 20 > MAX_EVENTS {
            return Err("Invalid TinyTask recording size.".into());
        }
        let mut previous = None;
        let mut pointer = None;
        self.tape.events.reserve(bytes.len() / 20);
        for row in bytes.as_chunks::<20>().0 {
            let word = |n: usize| u32::from_le_bytes(row[n..n + 4].try_into().unwrap());
            let (msg, low, high, time) = (word(0), word(4), word(8), word(12));
            if let Some(last) = previous {
                self.delay(time.wrapping_sub(last))?;
            }
            previous = Some(time);
            match msg {
                0x100 | 0x101 | 0x104 | 0x105 => self.key(low as u8, msg & 1 == 0)?,
                0x200..=0x202 | 0x204 | 0x205 | 0x207 | 0x208 => {
                    let pos = (low as i32, high as i32);
                    if msg == 0x200 || pointer != Some(pos) {
                        self.position(pos.0, pos.1)?;
                        pointer = Some(pos);
                    }
                    if msg != 0x200 {
                        let button = match msg {
                            0x201 | 0x202 => 1,
                            0x204 | 0x205 => 3,
                            _ => 2,
                        };
                        self.emit(Action::Button(button, matches!(msg, 0x201 | 0x204 | 0x207)))?;
                    }
                }
                _ => return Err(format!("Unsupported TinyTask event {msg:#x}.").into()),
            }
        }
        Ok(())
    }
}
