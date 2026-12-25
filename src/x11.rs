// Made by Nordan
use crate::{
    Result, Shortcut,
    settings::{ALT, CTRL, SHIFT},
    tape::Action,
};
use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        xinput::{self, ConnectionExt as _, XIEventMask as Mask},
        xproto::{self, ConnectionExt as _, GrabMode, ModMask},
        xtest::ConnectionExt as _,
    },
    rust_connection::RustConnection,
};

type Keyboard = (RustConnection, u32, (u16, u16), u8);

fn keyboard(shortcut: Shortcut) -> Result<Keyboard> {
    let symbol = match shortcut.vk {
        112..=123 => 0xffbe + u32::from(shortcut.vk - 112),
        vk => u32::from(vk.to_ascii_lowercase()),
    };
    let (conn, index) = x11rb::connect(None)?;
    let setup = conn.setup();
    let screen = setup.roots.get(index).ok_or("Missing X11 screen.")?;
    let root = screen.root;
    let size = (screen.width_in_pixels, screen.height_in_pixels);
    let first = setup.min_keycode;
    let count = setup.max_keycode.checked_sub(first)
        .and_then(|n| n.checked_add(1))
        .ok_or("Invalid keyboard range.")?;
    let map = conn.get_keyboard_mapping(first, count)?.reply()?;
    let code = map
        .keysyms
        .chunks(usize::from(map.keysyms_per_keycode).max(1))
        .position(|keys| keys.first() == Some(&symbol))
        .and_then(|n| first.checked_add(u8::try_from(n).ok()?))
        .ok_or("Shortcut missing from this keyboard layout.")?;

    Ok((conn, root, size, code))
}

fn grab(conn: &RustConnection, root: u32, key: u8, shortcut: Shortcut) -> Result<()> {
    let mut mods = ModMask::default();
    for (flag, mask) in [
        (CTRL, ModMask::CONTROL),
        (ALT, ModMask::M1),
        (SHIFT, ModMask::SHIFT),
    ] {
        if shortcut.mods & flag != 0 {
            mods |= mask;
        }
    }
    // Caps Lock and Num Lock must not disable shortcuts.
    let grabs = [
        ModMask::default(),
        ModMask::LOCK,
        ModMask::M2,
        ModMask::LOCK | ModMask::M2,
    ]
    .map(|extra| {
        conn.grab_key(
            false,
            root,
            mods | extra,
            key,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
        )
    });
    // Queue every grab before waiting for the server to acknowledge them.
    for grab in grabs {
        grab?.check()?;
    }
    Ok(())
}

pub struct GlobalKey {
    socket: std::os::unix::net::UnixStream,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl GlobalKey {
    pub fn register(
        pressed: iced::futures::channel::oneshot::Sender<()>,
        shortcut: Shortcut,
    ) -> Result<Self> {
        use std::os::fd::AsFd;
        let (conn, key) = if let Some(button) = shortcut.mouse_button() {
            let (conn, screen) = x11rb::connect(None)?;
            let root = conn.setup().roots[screen].root;
            conn.xinput_xi_query_version(2, 1)?.reply()?;
            conn.xinput_xi_select_events(root, &[xinput::EventMask {
                deviceid: xinput::Device::ALL_MASTER.into(),
                mask: vec![Mask::RAW_BUTTON_PRESS],
            }])?.check()?;
            (conn, if button > 3 { button + 4 } else { button })
        } else {
            let (conn, root, _, key) = keyboard(shortcut)?;
            grab(&conn, root, key, shortcut)?;
            (conn, key)
        };
        let socket = conn.stream().as_fd().try_clone_to_owned()?.into();
        let worker = std::thread::Builder::new().spawn(move || {
            while let Ok(event) = conn.wait_for_event() {
                if matches!(&event, Event::KeyPress(e) if e.detail == key)
                    || matches!(&event, Event::XinputRawButtonPress(e) if e.detail == u32::from(key))
                {
                    let _ = pressed.send(());
                    break;
                }
            }
        })?;
        Ok(Self {
            socket,
            worker: Some(worker),
        })
    }
}

impl Drop for GlobalKey {
    fn drop(&mut self) {
        // Closing the dedicated X11 connection releases the grabs and wakes wait_for_event.
        let _ = self.socket.shutdown(std::net::Shutdown::Both);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

// Appends pending events and returns true at Stop. The server reports only the current
// pointer position, so motion between two other events needs a single query.
fn collect(
    stop: u8,
    out: &mut Vec<Action>,
    mut next: impl FnMut() -> Result<Option<Event>>,
    mut pointer: impl FnMut() -> Result<Action>,
) -> Result<bool> {
    let mut locate = |out: &mut Vec<Action>| -> Result<()> {
        let point = pointer()?;
        if out.last() != Some(&point) {
            out.push(point);
        }
        Ok(())
    };
    let mut moved = false;
    let mut stopped = false;
    for _ in 0..256 {
        let Some(event) = next()? else {
            break;
        };
        let down = matches!(
            event,
            Event::XinputRawKeyPress(_) | Event::XinputRawButtonPress(_)
        );
        match event {
            Event::KeyPress(e) if e.detail == stop => {
                stopped = true;
                break;
            }
            Event::XinputRawKeyPress(e) | Event::XinputRawKeyRelease(e) => {
                if (8..=254).contains(&e.detail) {
                    if std::mem::take(&mut moved) {
                        locate(out)?;
                    }
                    out.push(Action::Key(e.detail as u8, false, down));
                }
            }
            Event::XinputRawMotion(_) => moved = true,
            Event::XinputRawButtonPress(e) | Event::XinputRawButtonRelease(e) => {
                moved = false;
                locate(out)?;
                match e.detail {
                    1..=3 => out.push(Action::Button(e.detail as u8, down)),
                    8..=9 => out.push(Action::Button(e.detail as u8 - 4, down)),
                    4..=7 if down => out.push(Action::Scroll(
                        if matches!(e.detail, 4 | 7) { 120 } else { -120 },
                        e.detail >= 6,
                    )),
                    _ => (),
                }
            }
            _ => (),
        }
    }
    if moved {
        locate(out)?;
    }
    Ok(stopped)
}

pub struct Device {
    conn: RustConnection,
    root: u32,
    stop: u8,
    size: (u16, u16),
}

impl Device {
    pub fn stop_code(&self) -> u8 {
        self.stop
    }

    pub fn open(shortcut: Shortcut) -> Result<Self> {
        let (conn, root, size, stop) = keyboard(shortcut)?;
        grab(&conn, root, stop, shortcut)
            .map_err(|_| format!("{shortcut} is in use. Change Stop in Settings."))?;
        conn.xtest_get_version(2, 2)?.reply()?;
        Ok(Self {
            conn,
            root,
            stop,
            size,
        })
    }

    pub fn record(&self, source: crate::settings::InputSource) -> Result<[bool; 256]> {
        let mut mask = Mask::default();
        let mut held = [false; 256];
        if source.keyboard() {
            let keys = self.conn.query_keymap()?.reply()?.keys;
            held = std::array::from_fn(|k| keys[k / 8] & (1 << (k % 8)) != 0);
            mask |= Mask::RAW_KEY_PRESS | Mask::RAW_KEY_RELEASE;
        }
        if source.mouse() {
            mask |= Mask::RAW_BUTTON_PRESS | Mask::RAW_BUTTON_RELEASE | Mask::RAW_MOTION;
        }
        self.conn.xinput_xi_query_version(2, 1)?.reply()?;
        self.conn
            .xinput_xi_select_events(
                self.root,
                &[xinput::EventMask {
                    deviceid: xinput::Device::ALL_MASTER.into(),
                    mask: vec![mask],
                }],
            )?
            .check()?;
        Ok(held)
    }

    fn pointer(&self) -> Result<Action> {
        let p = self.conn.query_pointer(self.root)?.reply()?;
        Ok(Action::Move(p.root_x.into(), p.root_y.into()))
    }

    pub fn poll(&self, out: &mut Vec<Action>) -> Result<bool> {
        collect(
            self.stop,
            out,
            || Ok(self.conn.poll_for_event()?),
            || self.pointer(),
        )
    }

    fn emit(&self, kind: u8, detail: u8, x: i16, y: i16) -> Result<()> {
        self.conn
            .xtest_fake_input(kind, detail, 0, self.root, x, y, 0)?
            .check()?;
        Ok(())
    }

    pub fn send(&self, action: Action) -> Result<()> {
        match action {
            Action::Key(k, _, down) => self.emit(
                if down {
                    xproto::KEY_PRESS_EVENT
                } else {
                    xproto::KEY_RELEASE_EVENT
                },
                k,
                0,
                0,
            ),
            Action::Relative(..) | Action::Absolute(..) => Err("This macro needs Wayland.".into()),
            Action::Move(x, y) => {
                if !(0..i32::from(self.size.0)).contains(&x)
                    || !(0..i32::from(self.size.1)).contains(&y)
                {
                    return Err("The recorded point is outside this desktop.".into());
                }
                self.emit(xproto::MOTION_NOTIFY_EVENT, 0, x.try_into()?, y.try_into()?)
            }
            Action::Button(n, down) => self.emit(
                if down {
                    xproto::BUTTON_PRESS_EVENT
                } else {
                    xproto::BUTTON_RELEASE_EVENT
                },
                if n > 3 { n + 4 } else { n },
                0,
                0,
            ),
            Action::Scroll(amount, horizontal) => {
                let button = match (horizontal, amount > 0) {
                    (false, true) => 4,
                    (false, false) => 5,
                    (true, false) => 6,
                    (true, true) => 7,
                };
                self.emit(xproto::BUTTON_PRESS_EVENT, button, 0, 0)?;
                self.emit(xproto::BUTTON_RELEASE_EVENT, button, 0, 0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOP: u8 = 76;

    fn key(detail: u32) -> xinput::RawKeyPressEvent {
        xinput::RawKeyPressEvent {
            detail,
            ..Default::default()
        }
    }

    fn button(detail: u32) -> xinput::RawButtonPressEvent {
        xinput::RawButtonPressEvent {
            detail,
            ..Default::default()
        }
    }

    fn stop() -> Event {
        Event::KeyPress(xproto::KeyPressEvent {
            detail: STOP,
            ..Default::default()
        })
    }

    // Each query returns a new position, so the output shows when it happened.
    fn record(events: Vec<Event>) -> (bool, Vec<Action>, usize) {
        let mut events = events.into_iter();
        let mut queries = 0;
        let mut out = vec![];
        let stopped = collect(
            STOP,
            &mut out,
            || Ok(events.next()),
            || {
                queries += 1;
                Ok(Action::Move(queries, 0))
            },
        )
        .unwrap();
        (stopped, out, events.len())
    }

    #[test]
    fn grouped_motion_keeps_its_place_between_keys_and_buttons() {
        let motion = || Event::XinputRawMotion(button(0));
        let (stopped, out, left) = record(vec![
            motion(),
            motion(),
            Event::XinputRawKeyPress(key(38)),
            Event::XinputRawKeyRelease(key(38)),
            motion(),
            motion(),
            Event::XinputRawButtonPress(button(1)),
            Event::XinputRawButtonRelease(button(1)),
            motion(),
            Event::XinputRawButtonPress(button(5)),
            motion(),
            motion(),
        ]);
        assert!(!stopped);
        assert_eq!(left, 0);
        assert_eq!(
            out,
            [
                Action::Move(1, 0),
                Action::Key(38, false, true),
                Action::Key(38, false, false),
                Action::Move(2, 0),
                Action::Button(1, true),
                Action::Move(3, 0),
                Action::Button(1, false),
                Action::Move(4, 0),
                Action::Scroll(-120, false),
                Action::Move(5, 0),
            ]
        );
    }

    #[test]
    fn stop_keeps_earlier_motion_and_leaves_later_events() {
        let motion = || Event::XinputRawMotion(button(0));
        let (stopped, out, left) = record(vec![motion(), motion(), stop(), motion()]);
        assert!(stopped);
        assert_eq!((out, left), (vec![Action::Move(1, 0)], 1));

        // The recorder drops the Stop key only if it is the last event.
        let raw = Event::XinputRawKeyPress(key(STOP.into()));
        let (stopped, out, _) = record(vec![motion(), raw, stop()]);
        assert!(stopped);
        assert_eq!(out, [Action::Move(1, 0), Action::Key(STOP, false, true)]);
    }
}
