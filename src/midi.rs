// Made by Nordan
use crate::{
    Result,
    platform::PadOutput,
    tape::{self, Tape},
};
use iced::futures::channel::mpsc;
use midir::{Ignore, MidiInput, MidiInputConnection, MidiInputPort};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path, sync::Arc, time::Instant};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pad {
    channel: u8,
    cc: bool,
    number: u8,
}

impl std::fmt::Display for Pad {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = if self.cc { "CC" } else { "Note" };
        write!(f, "Ch {}  {kind} {}", self.channel, self.number)
    }
}

#[derive(Default)]
struct Decoder {
    held: HashSet<Pad>,
}

impl Decoder {
    fn press(&mut self, data: &[u8]) -> Option<Pad> {
        let &[status, number @ 0..=127, value @ 0..=127] = data else {
            return None;
        };
        let kind = status >> 4;
        if !matches!(kind, 8 | 9 | 11) || (kind == 11 && number >= 120) {
            return None;
        }
        let pad = Pad {
            channel: (status & 15) + 1,
            cc: kind == 11,
            number,
        };
        if kind == 8 || value == 0 {
            self.held.remove(&pad);
            return None;
        }
        self.held.insert(pad).then_some(pad)
    }
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub pad: Pad,
    generation: u64,
    when: Instant,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub pad: Pad,
    pub name: String,
    pub tape: Arc<Tape>,
}

#[derive(Default)]
pub struct Pads {
    pub visible: bool,
    pub learning: bool,
    pub selected: usize,
    pub ports: Vec<(String, MidiInputPort)>,
    pub port: usize,
    pub bindings: Vec<Binding>,
    pub dirty: bool,
    pub removed: Option<Binding>,
    pub pending: Option<Pad>,
    connection: Option<MidiInputConnection<Decoder>>,
    generation: u64,
    since: Option<Instant>,
    pub output: Option<PadOutput>,
}

impl Pads {
    pub fn connected(&self) -> bool {
        self.connection.is_some()
    }

    pub fn scan(&mut self) -> Result<()> {
        self.disconnect();
        self.ports.clear();
        self.port = 0;
        let input = MidiInput::new("TaskCraft")?;
        for port in input.ports() {
            if let Ok(name) = input.port_name(&port) {
                self.ports.push((name, port));
            }
        }
        Ok(())
    }

    pub fn connect(&mut self) -> Result<mpsc::Receiver<Hit>> {
        let (name, port) = self.ports.get(self.port).ok_or("Select a MIDI input.")?;
        let mut input = MidiInput::new("TaskCraft")?;
        if input.port_name(port).as_ref().ok() != Some(name) {
            return Err("MIDI device changed. Refresh the list.".into());
        }
        input.ignore(Ignore::All);
        let (mut tx, rx) = mpsc::channel(16);
        let generation = self.generation.wrapping_add(1);
        let conn = input
            .connect(
                port,
                "TaskCraft pads",
                move |_, data, state| {
                    if let Some(pad) = state.press(data) {
                        let _ = tx.try_send(Hit {
                            generation,
                            pad,
                            when: Instant::now(),
                        });
                    }
                },
                Decoder::default(),
            )
            .map_err(|_| "Cannot open MIDI input. Close other MIDI apps and retry.")?;
        self.generation = generation;
        self.connection = Some(conn);
        self.reset();
        Ok(rx)
    }

    pub fn disconnect(&mut self) {
        self.connection = None;
        self.output = None;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.pending = None;
        self.learning = false;
        self.since = Some(Instant::now());
    }

    pub fn accepts(&self, hit: &Hit) -> bool {
        self.connected()
            && self.generation == hit.generation
            && self.since.is_some_and(|t| hit.when >= t)
            && hit.when.elapsed().as_millis() < 250
    }

    pub fn select(&mut self, pad: Pad) -> bool {
        if let Some(i) = self.bindings.iter().position(|b| b.pad == pad) {
            self.selected = i;
            true
        } else {
            false
        }
    }

    pub fn assign(&mut self, binding: Binding) -> Result<()> {
        let index = self.bindings.iter().position(|b| b.pad == binding.pad);
        let count = self
            .bindings
            .iter()
            .filter(|b| b.pad != binding.pad)
            .map(|b| b.tape.events.len())
            .sum::<usize>();
        if (index.is_none() && self.bindings.len() >= 128)
            || count + binding.tape.events.len() > tape::MAX_EVENTS
        {
            return Err("Pad set full. Save a smaller set.".into());
        }
        self.removed = if let Some(i) = index {
            self.selected = i;
            Some(std::mem::replace(&mut self.bindings[i], binding))
        } else {
            self.selected = self.bindings.len();
            self.bindings.push(binding);
            None
        };
        self.dirty = true;
        self.reset();
        Ok(())
    }

    pub fn remove(&mut self) {
        self.removed = Some(self.bindings.remove(self.selected));
        self.selected = self.selected.min(self.bindings.len().saturating_sub(1));
        self.dirty = true;
        self.reset();
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        validate(&self.bindings)?;
        tape::save_json(path, &(1u8, &self.bindings))
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        let (version, bindings): (u8, Vec<Binding>) = tape::load_json(path, tape::FILE_LIMIT)?;
        if version != 1 {
            return Err("Unknown pad set format.".into());
        }
        validate(&bindings)?;
        self.disconnect();
        self.bindings = bindings;
        self.selected = 0;
        self.removed = None;
        self.dirty = false;
        Ok(())
    }
}

fn validate(bindings: &[Binding]) -> Result<()> {
    let mut pads = HashSet::new();
    if bindings.len() > 128
        || bindings.iter().map(|b| b.tape.events.len()).sum::<usize>() > tape::MAX_EVENTS
    {
        return Err("Pad set too large.".into());
    }
    for b in bindings {
        if !(1..=16).contains(&b.pad.channel)
            || b.pad.number > if b.pad.cc { 119 } else { 127 }
            || !pads.insert(b.pad)
            || b.name.len() > 1024
            || b.name.contains(char::is_control)
        {
            return Err("Invalid MIDI pad assignment.".into());
        }
        b.tape.validate()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tape::Action;
    #[test]
    fn one_press_per_note_or_cc_until_release() {
        let mut d = Decoder::default();
        let p = d.press(&[0x90, 60, 127]).unwrap();
        assert_eq!(p.to_string(), "Ch 1  Note 60");
        assert!(d.press(&[0x90, 60, 111]).is_none());
        assert_ne!(d.press(&[0x91, 60, 127]).unwrap(), p);
        assert!(d.press(&[0x80, 60, 80]).is_none());
        assert_eq!(d.press(&[0x90, 60, 50]), Some(p));
        assert!(d.press(&[0x90, 60, 0]).is_none());
        assert_eq!(d.press(&[0x90, 60, 30]), Some(p));
        let cc = d.press(&[0xb0, 60, 127]).unwrap();
        assert_ne!(cc, p);
        assert!(d.press(&[0xb0, 60, 55]).is_none());
        assert!(d.press(&[0xb0, 60, 0]).is_none());
        assert_eq!(d.press(&[0xb0, 60, 1]), Some(cc));
        for msg in [
            &[0xf8][..],
            &[0x90, 60],
            &[0xb0, 123, 1],
            &[0xe0, 1, 100],
            &[0x90, 128, 1],
        ] {
            assert!(d.press(msg).is_none());
        }
    }

    #[test]
    fn bank_roundtrip_replace_and_reject_bad_data() {
        let mut p = Pads::default();
        let mut t = Tape::new();
        t.events.push((0, Action::Button(1, true)));
        let mut b = Binding {
            pad: Pad {
                channel: 1,
                number: 44,
                cc: false,
            },
            name: "One".into(),
            tape: Arc::new(t),
        };
        p.assign(b.clone()).unwrap();
        b.pad.number = 45;
        b.name = "Two".into();
        p.assign(b.clone()).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bank.taskpads");
        p.save(&path).unwrap();
        p.remove();
        p.load(&path).unwrap();
        assert!(p.select(b.pad));
        assert_eq!(p.bindings[p.selected].name, "Two");
        b.name = "Three".into();
        p.assign(b.clone()).unwrap();
        assert_eq!(p.bindings.len(), 2);
        assert_eq!(p.removed.as_ref().unwrap().name, "Two");
        tape::save_json(&path, &(1, [b.clone(), b])).unwrap();
        assert!(p.load(&path).is_err());
        assert_eq!(p.bindings[1].name, "Three");
    }
}
