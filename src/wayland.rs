// Made by Nordan
#[path = "kwin.rs"]
mod kwin;

use crate::{
    Result, Shortcut,
    settings::{InputSource, ModifiersDown},
    tape::Action,
    wayland_input::{BUTTONS, Frame},
};
use evdev::{
    AbsInfo, AbsoluteAxisCode as Abs, AttributeSet, EventType, InputEvent, KeyCode,
    RelativeAxisCode as Axis, UinputAbsSetup, raw_stream::RawDevice, uinput::VirtualDevice,
};
use iced::futures::channel::oneshot::Sender;
use nix::{
    errno::Errno,
    poll::{PollFd, PollFlags, PollTimeout, poll},
};
use std::{
    fs::{self, OpenOptions},
    io,
    os::{
        fd::{AsFd, AsRawFd},
        unix::{fs::OpenOptionsExt, net::UnixStream},
    },
    thread::{self, JoinHandle},
};

const KEYBOARD: &str = "TaskCraft Keyboard";
const POINTER: &str = "TaskCraft Absolute Pointer";
const MOUSE: &str = "TaskCraft Mouse";

// EVIOCSMASK applies only to our descriptor. Outside Record, let the kernel
// deliver only the shortcut key and its modifiers, without MSC_SCAN events.
#[repr(C)]
struct InputMask {
    kind: u32,
    size: u32,
    bits: u64,
}

nix::ioctl_write_ptr!(set_mask, b'E', 0x93, InputMask);

fn allow_only(file: &fs::File, kind: u16, codes: &[u16]) -> Result<()> {
    let mut bits = [0usize; 320 / usize::BITS as usize];
    let width = usize::BITS as usize;
    for &code in codes {
        let word = bits
            .get_mut(code as usize / width)
            .ok_or("Invalid input code.")?;
        *word |= 1 << (code as usize % width);
    }
    let mask = InputMask {
        kind: kind.into(),
        size: size_of_val(&bits) as u32,
        bits: bits.as_ptr() as u64,
    };
    // SAFETY: both the kernel input_mask and its bitmap live until the ioctl returns.
    unsafe { set_mask(file.as_raw_fd(), &mask)? };
    Ok(())
}

struct Source {
    device: RawDevice,
    frame: Frame,
    modifiers: ModifiersDown,
    pointer: Option<Pointer>,
}

// Hyper-V presents the mouse as two absolute axes instead of relative motion.
struct Pointer {
    range: [AbsInfo; 2],
    point: [u16; 2],
    moved: bool,
}

impl Pointer {
    fn open(device: &RawDevice) -> Result<Self> {
        let mut axes = device.get_absinfo()?;
        let x = axes
            .find(|(a, _)| *a == Abs::ABS_X)
            .ok_or("Missing X axis.")?
            .1;
        let y = axes
            .find(|(a, _)| *a == Abs::ABS_Y)
            .ok_or("Missing Y axis.")?
            .1;
        let mut p = Self {
            range: [x, y],
            point: [0; 2],
            moved: false,
        };
        for i in 0..2 {
            p.update(i, p.range[i].value());
        }
        Ok(p)
    }

    fn update(&mut self, i: usize, value: i32) {
        let range = self.range[i];
        let span = (i64::from(range.maximum()) - i64::from(range.minimum())).max(1);
        let pos = (i64::from(value) - i64::from(range.minimum())).clamp(0, span);
        self.point[i] = ((pos * 65535 + span / 2) / span) as u16;
        self.moved = true;
    }

    fn input(&mut self, event: InputEvent, out: &mut Vec<Action>) {
        if event.event_type() == EventType::ABSOLUTE && event.code() <= 1 {
            self.update(event.code() as usize, event.value());
        } else if (self.moved && event.event_type() == EventType::SYNCHRONIZATION && event.code() == 0)
            || (event.event_type() == EventType::KEY && BUTTONS.contains(&event.code()))
        {
            out.push(Action::Absolute(self.point[0], self.point[1]));
            self.moved = false;
        }
    }
}

#[derive(Clone, Copy)]
struct Hotkey {
    key: KeyCode,
    mods: u8,
}

impl Hotkey {
    fn new(binding: Shortcut) -> Result<Self> {
        if let Some(button) = binding.mouse_button() {
            return Ok(Self {
                key: KeyCode(BUTTONS[usize::from(button - 1)]),
                mods: 0,
            });
        }
        let code = crate::import::evdev(binding.vk).ok_or("Unsupported Wayland shortcut.")?;
        Ok(Self {
            key: KeyCode(u16::from(code)),
            mods: binding.mods,
        })
    }

    fn pressed(self, held: &mut ModifiersDown, e: InputEvent) -> bool {
        if e.event_type() != EventType::KEY || e.value() == 2 {
            return false;
        }
        if let Ok(code) = u8::try_from(e.code()) {
            held.update(code, e.value() == 1);
        }
        e.code() == self.key.0 && e.value() == 1 && self.mods == held.mask()
    }
}

fn sources(shortcut: Hotkey, source: Option<InputSource>) -> Result<Vec<Source>> {
    let record_mouse = source.is_some_and(InputSource::mouse);
    let mut inputs = vec![];
    let mut has_keyboard = false;
    let entries = fs::read_dir("/dev/input").map_err(|_| "Wayland needs access to /dev/input.")?;
    for entry in entries.flatten() {
        if !entry.file_name().as_encoded_bytes().starts_with(b"event") {
            continue;
        }
        let Ok(file) = OpenOptions::new()
            .read(true)
            .custom_flags(nix::libc::O_NONBLOCK | nix::libc::O_NOFOLLOW)
            .open(entry.path())
        else {
            continue;
        };
        if source.is_none() {
            allow_only(
                &file,
                EventType::KEY.0,
                &[shortcut.key.0, 29, 97, 42, 54, 56, 100],
            )?;
            allow_only(&file, 0, &[EventType::KEY.0])?;
        } else if source == Some(InputSource::Mouse) {
            // Keep Stop active without receiving the rest of the keyboard.
            let mut keys = vec![shortcut.key.0, 29, 97, 42, 54, 56, 100];
            keys.extend(BUTTONS);
            allow_only(&file, EventType::KEY.0, &keys)?;
            allow_only(
                &file,
                0,
                &[EventType::KEY.0, EventType::RELATIVE.0, EventType::ABSOLUTE.0],
            )?;
        } else if !record_mouse {
            allow_only(&file, 0, &[EventType::KEY.0])?;
        }
        let Ok(device) = RawDevice::from_fd(file.into()) else {
            continue;
        };
        if matches!(device.name(), Some(KEYBOARD | MOUSE | POINTER)) {
            continue;
        }
        let Some(keys) = device.supported_keys() else {
            continue;
        };
        let keyboard = keys.contains(shortcut.key);
        let mouse = keys.contains(KeyCode::BTN_LEFT)
            && device
                .supported_relative_axes()
                .is_some_and(|a| a.contains(Axis::REL_X) && a.contains(Axis::REL_Y));
        let absolute = record_mouse
            && !mouse
            && keys.contains(KeyCode::BTN_LEFT)
            && !keys.contains(KeyCode::BTN_TOOL_FINGER)
            && !keys.contains(KeyCode::BTN_TOUCH)
            && device
                .supported_absolute_axes()
                .is_some_and(|axes| axes.contains(Abs::ABS_X) && axes.contains(Abs::ABS_Y));
        if keyboard || absolute || (record_mouse && mouse) {
            has_keyboard |= keyboard;
            let mut modifiers = ModifiersDown::default();
            if keyboard && let Ok(state) = device.get_key_state() {
                for key in [29, 97, 42, 54, 56, 100] {
                    modifiers.update(key, state.contains(KeyCode(key.into())));
                }
            }
            inputs.push(Source {
                modifiers,
                pointer: absolute.then(|| Pointer::open(&device)).transpose()?,
                device,
                frame: Frame::default(),
            });
        }
    }
    if !has_keyboard {
        return Err("Wayland needs a readable keyboard in /dev/input.".into());
    }
    Ok(inputs)
}

fn shortcut_pressed(inputs: &mut [Source], shortcut: Hotkey) -> Result<bool> {
    for input in inputs {
        match input.device.fetch_events() {
            Ok(mut events) => {
                if events.any(|e| shortcut.pressed(&mut input.modifiers, e)) {
                    return Ok(true);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(false)
}

pub struct GlobalKey {
    cancel: UnixStream,
    worker: Option<JoinHandle<()>>,
}

impl GlobalKey {
    pub fn register(pressed: Sender<()>, binding: Shortcut) -> Result<Self> {
        let shortcut = Hotkey::new(binding)?;
        let mut inputs = sources(shortcut, None)?;
        let (cancel, wake) = UnixStream::pair()?;
        let worker = thread::Builder::new().spawn(move || {
            loop {
                let mut fds = vec![PollFd::new(wake.as_fd(), PollFlags::POLLIN)];
                fds.extend(
                    inputs
                        .iter()
                        .map(|s| PollFd::new(s.device.as_fd(), PollFlags::POLLIN)),
                );
                match poll(&mut fds, PollTimeout::NONE) {
                    Err(Errno::EINTR) => continue,
                    Err(_) => break,
                    Ok(_) if fds[0].any().unwrap_or(true) => break,
                    Ok(_) => (),
                }
                match shortcut_pressed(&mut inputs, shortcut) {
                    Ok(true) => {
                        let _ = pressed.send(());
                        break;
                    }
                    Ok(false) => (),
                    Err(_) => break,
                }
            }
        })?;
        Ok(Self {
            cancel,
            worker: Some(worker),
        })
    }
}

impl Drop for GlobalKey {
    fn drop(&mut self) {
        let _ = self.cancel.shutdown(std::net::Shutdown::Both);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub struct Device {
    cursor: Option<kwin::Cursor>,
    stop: Hotkey,
    inputs: Vec<Source>,
    recording: bool,
    output: Option<SharedOutput>,
}

impl Device {
    pub fn stop_code(&self) -> u8 {
        self.stop.key.0 as u8
    }

    pub fn open(
        recording: bool,
        pads: Option<SharedOutput>,
        absolute: bool,
        binding: Shortcut,
    ) -> Result<Self> {
        let stop = Hotkey::new(binding)?;
        let inputs = sources(stop, None)?;
        let output = if recording {
            None
        } else {
            Some(match pads {
                Some(p) => p,
                None => Output::shared(absolute)?,
            })
        };
        Ok(Self {
            inputs,
            cursor: None,
            stop,
            recording: false,
            output,
        })
    }

    pub fn record(&mut self, source: InputSource) -> Result<[bool; 256]> {
        if source.mouse() {
            self.cursor = kwin::Cursor::start()
                .map_err(|_| "Cannot read the KDE cursor. Check KWin scripting access.")?;
        }
        self.inputs = sources(self.stop, Some(source))?;
        self.recording = true;
        // Frame already drops evdev repeat events.
        Ok([false; 256])
    }

    pub fn poll(&mut self, out: &mut Vec<Action>) -> Result<bool> {
        if !self.recording {
            return shortcut_pressed(&mut self.inputs, self.stop);
        }
        for source in &mut self.inputs {
            let events = match source.device.fetch_events() {
                Ok(events) => events,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                Err(e) => return Err(e.into()),
            };
            for e in events {
                if let Some(p) = &mut source.pointer {
                    p.input(e, out);
                }
                if self.stop.pressed(&mut source.modifiers, e) {
                    if let Some(cursor) = &mut self.cursor {
                        cursor.poll(out)?;
                    }
                    return Ok(true);
                }
                source
                    .frame
                    .input(e.event_type().0, e.code(), e.value(), out)?;
            }
        }
        if let Some(cursor) = &mut self.cursor {
            cursor.poll(out)?;
        }
        Ok(false)
    }

    pub fn send(&mut self, action: Action) -> Result<()> {
        self.output
            .as_mut()
            .ok_or("Playback is not active.")?
            .lock()
            .map_err(|_| "MIDI output failed.")?
            .send(action)
    }
}

pub type SharedOutput = std::sync::Arc<std::sync::Mutex<Output>>;

pub struct Output {
    keyboard: VirtualDevice,
    mouse: VirtualDevice,
    pointer: Option<VirtualDevice>,
}

impl Output {
    pub fn shared(absolute: bool) -> Result<SharedOutput> {
        let keys: AttributeSet<_> = (1..=255).map(KeyCode).collect();
        let buttons: AttributeSet<_> = BUTTONS.into_iter().map(KeyCode).collect();
        let axes: AttributeSet<_> = [Axis::REL_X, Axis::REL_Y, Axis::REL_WHEEL, Axis::REL_HWHEEL]
            .into_iter()
            .collect();
        let builder = || {
            VirtualDevice::builder().map_err(|_| "Wayland playback needs access to /dev/uinput.")
        };
        let keyboard = builder()?.name(KEYBOARD).with_keys(&keys)?.build()?;
        let mouse = builder()?
            .name(MOUSE)
            .with_keys(&buttons)?
            .with_relative_axes(&axes)?
            .build()?;
        let pointer = if absolute {
            let axis = |code| UinputAbsSetup::new(code, AbsInfo::new(0, 0, 65535, 0, 0, 0));
            Some(
                builder()?
                    .name(POINTER)
                    .with_keys(&buttons)?
                    .with_absolute_axis(&axis(Abs::ABS_X))?
                    .with_absolute_axis(&axis(Abs::ABS_Y))?
                    .build()?,
            )
        } else {
            None
        };
        Ok(std::sync::Arc::new(std::sync::Mutex::new(Self {
            pointer,
            keyboard,
            mouse,
        })))
    }

    fn send(&mut self, action: Action) -> Result<()> {
        let key = |code, down: bool| InputEvent::new(EventType::KEY.0, code, down.into());
        let rel = |axis: Axis, value| InputEvent::new(EventType::RELATIVE.0, axis.0, value);
        match action {
            Action::Key(k, false, down) if k != 0 => {
                self.keyboard.emit(&[key(k.into(), down)])?;
            }
            Action::Absolute(x, y) => self
                .pointer
                .as_mut()
                .ok_or("Absolute pointer unavailable.")?
                .emit(&[
                    InputEvent::new(EventType::ABSOLUTE.0, Abs::ABS_X.0, x.into()),
                    InputEvent::new(EventType::ABSOLUTE.0, Abs::ABS_Y.0, y.into()),
                ])?,
            Action::Relative(x, y) => self
                .mouse
                .emit(&[rel(Axis::REL_X, x.into()), rel(Axis::REL_Y, y.into())])?,
            Action::Button(n @ 1..=5, down) => {
                self.mouse.emit(&[key(BUTTONS[n as usize - 1], down)])?
            }
            Action::Scroll(amount, horizontal) => {
                let axis = if horizontal {
                    Axis::REL_HWHEEL
                } else {
                    Axis::REL_WHEEL
                };
                self.mouse.emit(&[rel(axis, i32::from(amount) / 120)])?;
            }
            _ => return Err("Invalid Wayland event.".into()),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absolute_axes_are_normalized_and_sent_as_a_pair() {
        let range = AbsInfo::new(0, -100, 100, 0, 0, 0);
        let mut p = Pointer {
            range: [range; 2],
            point: [0; 2],
            moved: false,
        };
        let mut output = vec![];
        p.input(InputEvent::new(3, 0, 0), &mut output);
        p.input(InputEvent::new(3, 1, 150), &mut output);
        assert!(output.is_empty());
        p.input(InputEvent::new(0, 0, 0), &mut output);
        assert_eq!(output, [Action::Absolute(32768, 65535)]);
    }
}
