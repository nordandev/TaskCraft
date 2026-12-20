// Made by Nordan
use crate::{Result, Shortcut, tape::Action};
use std::{cell::RefCell, io, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

#[derive(Clone)]
pub struct PadOutput;
impl PadOutput {
    pub fn prepare(_absolute: bool) -> Result<Self> {
        Ok(Self)
    }
}

pub struct GlobalKey {
    id: u32,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl GlobalKey {
    pub fn register(
        pressed: iced::futures::channel::oneshot::Sender<()>,
        shortcut: Shortcut,
    ) -> Result<Self> {
        let (ready, registration) = std::sync::mpsc::channel();
        let worker = std::thread::Builder::new().spawn(move || {
            // A thread hotkey needs a message queue independent of the Iced event loop.
            unsafe {
                let mut msg = MSG::default();
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
                if RegisterHotKey(
                    null_mut(),
                    1,
                    MOD_NOREPEAT | u32::from(shortcut.mods),
                    shortcut.vk.into(),
                ) == 0
                {
                    return;
                }
                if ready.send(GetCurrentThreadId()).is_ok() {
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        if msg.message == WM_APP {
                            break;
                        }
                        if msg.message == WM_HOTKEY && msg.wParam == 1 {
                            let _ = pressed.send(());
                            break;
                        }
                    }
                }
                UnregisterHotKey(null_mut(), 1);
            }
        })?;
        let id = registration.recv()?;
        Ok(Self {
            id,
            worker: Some(worker),
        })
    }
}

impl Drop for GlobalKey {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            if !worker.is_finished() {
                // Wake the thread that owns the registration before joining it.
                unsafe {
                    PostThreadMessageW(self.id, WM_APP, 0, 0);
                }
            }
            let _ = worker.join();
        }
    }
}

thread_local! {
    static QUEUE: RefCell<Vec<Action>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // Windows passes a KBDLLHOOKSTRUCT for the duration of this callback.
        let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        if k.flags & LLKHF_INJECTED == 0 && (8..=254).contains(&k.vkCode) {
            QUEUE.with_borrow_mut(|q| {
                q.push(Action::Key(
                    k.vkCode as u8,
                    k.flags & LLKHF_EXTENDED != 0,
                    k.flags & LLKHF_UP == 0,
                ))
            });
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // Windows passes an MSLLHOOKSTRUCT for the duration of this callback.
        let m = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        if m.flags & LLMHF_INJECTED == 0 {
            let msg = w as u32;
            let data = (m.mouseData >> 16) as i16;
            let action = match msg {
                WM_LBUTTONDOWN | WM_LBUTTONUP => Some(Action::Button(1, msg == WM_LBUTTONDOWN)),
                WM_MBUTTONDOWN | WM_MBUTTONUP => Some(Action::Button(2, msg == WM_MBUTTONDOWN)),
                WM_RBUTTONDOWN | WM_RBUTTONUP => Some(Action::Button(3, msg == WM_RBUTTONDOWN)),
                WM_XBUTTONDOWN | WM_XBUTTONUP => Some(Action::Button(
                    if data == 1 { 4 } else { 5 },
                    msg == WM_XBUTTONDOWN,
                )),
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL if data != 0 => Some(Action::Scroll(
                    data.clamp(-1200, 1200),
                    msg == WM_MOUSEHWHEEL,
                )),
                _ => None,
            };
            QUEUE.with_borrow_mut(|q| {
                q.push(Action::Move(m.pt.x, m.pt.y));
                if let Some(a) = action {
                    q.push(a);
                }
            });
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

pub struct Device {
    hooks: [HHOOK; 2],
    stop: Shortcut,
    screen: [i32; 4],
}

impl Device {
    pub fn stop_code(&self) -> u8 {
        self.stop.vk
    }

    pub fn open(
        _recording: bool,
        _pads: Option<&PadOutput>,
        _absolute: bool,
        stop: Shortcut,
    ) -> Result<Self> {
        // Both the hotkey and the hooks belong to this session's worker thread.
        unsafe {
            if RegisterHotKey(
                null_mut(),
                1,
                MOD_NOREPEAT | u32::from(stop.mods),
                stop.vk.into(),
            ) == 0
            {
                return Err(format!("{stop} is in use. Change Stop in Settings.").into());
            }
            Ok(Self {
                hooks: [null_mut(); 2],
                stop,
                screen: [
                    SM_XVIRTUALSCREEN,
                    SM_YVIRTUALSCREEN,
                    SM_CXVIRTUALSCREEN,
                    SM_CYVIRTUALSCREEN,
                ]
                .map(|n| GetSystemMetrics(n)),
            })
        }
    }

    pub fn record(&mut self) -> Result<[bool; 256]> {
        unsafe {
            let held = std::array::from_fn(|vk| GetAsyncKeyState(vk as i32) < 0);
            let module = GetModuleHandleW(null_mut());
            for (slot, (kind, callback)) in self.hooks.iter_mut().zip([
                (
                    WH_KEYBOARD_LL,
                    keyboard as unsafe extern "system" fn(_, _, _) -> _,
                ),
                (WH_MOUSE_LL, mouse),
            ]) {
                *slot = SetWindowsHookExW(kind, Some(callback), module, 0);
                if slot.is_null() {
                    return Err(io::Error::last_os_error().into());
                }
            }
            Ok(held)
        }
    }

    pub fn poll(&self, out: &mut Vec<Action>) -> Result<bool> {
        let mut msg = MSG::default();
        // PeekMessage also dispatches the low-level hook callbacks on this thread.
        unsafe {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_HOTKEY {
                    return Ok(true);
                }
            }
            if self.stop.mods == 0 && GetAsyncKeyState(self.stop.vk.into()) < 0 {
                return Ok(true);
            }
        }
        QUEUE.with_borrow_mut(|q| out.append(q));
        Ok(false)
    }

    pub fn send(&self, action: Action) -> Result<()> {
        let mut input = INPUT::default();
        match action {
            Action::Key(key, extended, down) => {
                if key == self.stop.vk && self.stop.mods == 0 {
                    return Err(format!("{} is reserved for Stop.", self.stop).into());
                }
                input.r#type = INPUT_KEYBOARD;
                input.Anonymous.ki = KEYBDINPUT {
                    wVk: key.into(),
                    dwFlags: if down { 0 } else { KEYEVENTF_KEYUP }
                        | if extended { KEYEVENTF_EXTENDEDKEY } else { 0 },
                    ..Default::default()
                };
            }
            _ => {
                let mut m = MOUSEINPUT::default();
                m.dwFlags = match action {
                    Action::Move(x, y) => {
                        let [left, top, width, height] = self.screen;
                        m.dx = absolute(x, left, width)?;
                        m.dy = absolute(y, top, height)?;
                        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK
                    }
                    Action::Button(1, down) => {
                        if down {
                            MOUSEEVENTF_LEFTDOWN
                        } else {
                            MOUSEEVENTF_LEFTUP
                        }
                    }
                    Action::Button(2, down) => {
                        if down {
                            MOUSEEVENTF_MIDDLEDOWN
                        } else {
                            MOUSEEVENTF_MIDDLEUP
                        }
                    }
                    Action::Button(3, down) => {
                        if down {
                            MOUSEEVENTF_RIGHTDOWN
                        } else {
                            MOUSEEVENTF_RIGHTUP
                        }
                    }
                    Action::Button(n, down) => {
                        m.mouseData = if n == 4 { 1 } else { 2 };
                        if down {
                            MOUSEEVENTF_XDOWN
                        } else {
                            MOUSEEVENTF_XUP
                        }
                    }
                    Action::Scroll(delta, horizontal) => {
                        m.mouseData = delta as u32;
                        if horizontal {
                            MOUSEEVENTF_HWHEEL
                        } else {
                            MOUSEEVENTF_WHEEL
                        }
                    }
                    Action::Relative(..) | Action::Absolute(..) => {
                        return Err("This macro needs Wayland.".into());
                    }
                    Action::Key(..) => unreachable!(),
                };
                input.r#type = INPUT_MOUSE;
                input.Anonymous.mi = m;
            }
        }
        // The INPUT union above contains the member selected by its type.
        if unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) } != 1 {
            return Err("Windows blocked playback. Check the target window's permissions.".into());
        }
        Ok(())
    }
}

fn absolute(value: i32, origin: i32, extent: i32) -> Result<i32> {
    let pixel = i64::from(value) - i64::from(origin);
    if !(0..i64::from(extent)).contains(&pixel) {
        return Err("The recorded point is outside this desktop.".into());
    }
    Ok(((pixel * 65536 + 32768) / i64::from(extent)) as i32)
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            for hook in self.hooks {
                if !hook.is_null() {
                    UnhookWindowsHookEx(hook);
                }
            }
            UnregisterHotKey(null_mut(), 1);
        }
    }
}

#[test]
fn negative_monitor_coordinates() {
    assert!(absolute(-1920, -1920, 3840).unwrap() >= 0);
    assert!(absolute(1919, -1920, 3840).unwrap() < 65536);
    assert!(absolute(1920, -1920, 3840).is_err());
    assert!(absolute(i32::MIN, 1, 2000).is_err());
}
