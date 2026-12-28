// Made by Nordan
use crate::{Result, Shortcut, tape::Action};
use std::{
    io,
    ptr::null_mut,
    sync::{Mutex, OnceLock},
};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{
        Input::{
            GetCurrentInputMessageSource, IMO_INJECTED, INPUT_MESSAGE_SOURCE, KeyboardAndMouse::*,
        },
        WindowsAndMessaging::*,
    },
};

#[derive(Clone, Default)]
pub struct PadOutput;
impl PadOutput {
    pub fn prepare(&self, _absolute: bool) -> Result<()> {
        Ok(())
    }
}

pub struct GlobalKey {
    id: u32,
    worker: Option<std::thread::JoinHandle<()>>,
}

thread_local! {
    static MOUSE_TRIGGER: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

unsafe extern "system" fn trigger_mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(w as u32, WM_MBUTTONDOWN | WM_XBUTTONDOWN) {
        let event = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        let button = match (w as u32, event.mouseData >> 16) {
            (WM_MBUTTONDOWN, _) => 2,
            (WM_XBUTTONDOWN, 1) => 4,
            (WM_XBUTTONDOWN, 2) => 5,
            _ => 0,
        };
        if event.flags & LLMHF_INJECTED == 0 && MOUSE_TRIGGER.get() == button {
            unsafe { PostThreadMessageW(GetCurrentThreadId(), WM_APP + 1, 0, 0) };
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

impl GlobalKey {
    pub fn register(
        pressed: iced::futures::channel::oneshot::Sender<()>,
        shortcut: Shortcut,
    ) -> Result<Self> {
        let (ready, registration) = std::sync::mpsc::channel();
        let worker = std::thread::Builder::new().spawn(move || {
            unsafe {
                let mut msg = MSG::default();
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
                let hook = if let Some(button) = shortcut.mouse_button() {
                    MOUSE_TRIGGER.set(button);
                    let hook = SetWindowsHookExW(
                        WH_MOUSE_LL,
                        Some(trigger_mouse),
                        GetModuleHandleW(null_mut()),
                        0,
                    );
                    if hook.is_null() {
                        return;
                    }
                    Some(hook)
                } else if RegisterHotKey(
                    null_mut(),
                    1,
                    MOD_NOREPEAT | u32::from(shortcut.mods),
                    shortcut.vk.into(),
                ) == 0
                {
                    return;
                } else {
                    None
                };
                if ready.send(GetCurrentThreadId()).is_ok() {
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        if msg.message == WM_APP {
                            break;
                        }
                        if (msg.message == WM_HOTKEY && msg.wParam == 1) || msg.message == WM_APP + 1 {
                            let _ = pressed.send(());
                            break;
                        }
                    }
                }
                if let Some(hook) = hook {
                    UnhookWindowsHookEx(hook);
                } else {
                    UnregisterHotKey(null_mut(), 1);
                }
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
                unsafe {
                    PostThreadMessageW(self.id, WM_APP, 0, 0);
                }
            }
            let _ = worker.join();
        }
    }
}

static UI_THREAD: OnceLock<u32> = OnceLock::new();
static QUEUE: Mutex<Vec<Action>> = Mutex::new(Vec::new());

pub fn init_ui_thread() {
    UI_THREAD.get_or_init(|| unsafe { GetCurrentThreadId() });
}

pub fn set_taskbar_icon(window: &dyn iced::window::Window) {
    use iced::window::raw_window_handle::RawWindowHandle;
    let Ok(handle) = window.window_handle() else { return };
    let RawWindowHandle::Win32(win) = handle.as_raw() else { return };
    unsafe {
        let icon = LoadImageW(
            GetModuleHandleW(null_mut()),
            std::ptr::without_provenance::<u16>(1),
            IMAGE_ICON,
            64,
            64,
            LR_SHARED,
        );
        if !icon.is_null() {
            SendMessageW(win.hwnd.get() as _, WM_SETICON, ICON_BIG as _, icon as _);
        }
    }
}

fn queue() -> std::sync::MutexGuard<'static, Vec<Action>> {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner())
}

fn window_key(vk: usize, bits: u32) -> Option<Action> {
    let extended = bits & (1 << 24) != 0;
    let scan = (bits >> 16) & 0xff;
    let key = match vk {
        16 if scan == 0x36 => VK_RSHIFT,
        16 => VK_LSHIFT,
        17 if extended => VK_RCONTROL,
        17 => VK_LCONTROL,
        18 if extended => VK_RMENU,
        18 => VK_LMENU,
        8..=254 => vk as u16,
        _ => return None,
    };
    Some(Action::Key(key as u8, extended, bits & (1 << 31) == 0))
}

unsafe extern "system" fn window_keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && let Some(key) = window_key(w, l as u32)
    {
        let mut source = INPUT_MESSAGE_SOURCE::default();
        if unsafe { GetCurrentInputMessageSource(&mut source) } == 0
            || source.originId != IMO_INJECTED
        {
            queue().push(key);
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        if k.flags & LLKHF_INJECTED == 0
            && (8..=254).contains(&k.vkCode)
            && Some(unsafe { GetWindowThreadProcessId(GetForegroundWindow(), null_mut()) })
                != UI_THREAD.get().copied()
        {
            queue().push(Action::Key(
                k.vkCode as u8,
                k.flags & LLKHF_EXTENDED != 0,
                k.flags & LLKHF_UP == 0,
            ));
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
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
            let mut q = queue();
            let point = Action::Move(m.pt.x, m.pt.y);
            if q.last() != Some(&point) {
                q.push(point);
            }
            if let Some(a) = action {
                q.push(a);
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

pub struct Device {
    hooks: [HHOOK; 3],
    stop: Shortcut,
    screen: [i32; 4],
}

fn stop_recording(events: &mut Vec<Action>, shortcut: Shortcut, notified: bool) -> bool {
    let pressed = |a: &Action| matches!(a, Action::Key(vk, _, true) if *vk == shortcut.vk);
    let index = if shortcut.mods == 0 {
        events.iter().position(pressed)
    } else if notified {
        events.iter().rposition(pressed)
    } else {
        None
    };
    if let Some(i) = index {
        events.truncate(i);
        return true;
    }
    notified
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
                hooks: [null_mut(); 3],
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

    pub fn record(&mut self, source: crate::settings::InputSource) -> Result<[bool; 256]> {
        unsafe {
            let held =
                std::array::from_fn(|vk| source.keyboard() && GetAsyncKeyState(vk as i32) < 0);
            let module = GetModuleHandleW(null_mut());
            let ui = *UI_THREAD.get().ok_or("Missing window thread.")?;
            queue().clear();
            for (slot, (enabled, kind, thread, callback)) in self.hooks.iter_mut().zip([
                (
                    source.keyboard(),
                    WH_KEYBOARD_LL,
                    0,
                    keyboard as unsafe extern "system" fn(_, _, _) -> _,
                ),
                (source.keyboard(), WH_KEYBOARD, ui, window_keyboard),
                (source.mouse(), WH_MOUSE_LL, 0, mouse),
            ]) {
                if !enabled {
                    continue;
                }
                *slot = SetWindowsHookExW(kind, Some(callback), module, thread);
                if slot.is_null() {
                    return Err(io::Error::last_os_error().into());
                }
            }
            Ok(held)
        }
    }

    pub fn poll(&self, out: &mut Vec<Action>) -> Result<bool> {
        let mut msg = MSG::default();
        let mut stop = false;
        unsafe {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_HOTKEY {
                    stop = true;
                    break;
                }
            }
            stop |= self.stop.mods == 0 && GetAsyncKeyState(self.stop.vk.into()) < 0;
        }
        if self.hooks.iter().any(|hook| !hook.is_null()) {
            std::mem::swap(out, &mut *queue());
            stop = stop_recording(out, self.stop, stop);
        }
        Ok(stop)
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
            queue().clear();
        }
    }
}

#[test]
fn quick_stop_does_not_enter_the_recording_before_the_hotkey_message() {
    let stop = Shortcut { vk: 121, mods: 0 };
    let letter = Action::Key(65, false, false);
    let down = Action::Key(121, false, true);
    let up = Action::Key(121, false, false);
    for notified in [false, true] {
        let mut events = vec![letter, down, up];
        assert!(stop_recording(&mut events, stop, notified));
        assert_eq!(events, [letter]);
    }
    let modified = Shortcut {
        mods: crate::settings::CTRL,
        ..stop
    };
    let mut events = vec![down, up];
    assert!(!stop_recording(&mut events, modified, false));
    assert_eq!(events, [down, up]);
    events.push(down);
    assert!(stop_recording(&mut events, modified, true));
    assert_eq!(events, [down, up]);
    assert!(stop_recording(&mut Vec::new(), stop, true));
}

#[test]
fn window_keys_match_global_keys() {
    assert_eq!(
        window_key(75, 0x00250001),
        Some(Action::Key(75, false, true))
    );
    assert_eq!(
        window_key(75, 0xc0250001),
        Some(Action::Key(75, false, false))
    );
    assert_eq!(
        window_key(16, 0x00360001),
        Some(Action::Key(161, false, true))
    );
    assert_eq!(
        window_key(17, 0x011d0001),
        Some(Action::Key(163, true, true))
    );
    assert_eq!(
        window_key(18, 0x80380001),
        Some(Action::Key(164, false, false))
    );
    assert_eq!(window_key(255, 0), None);
}

#[test]
fn negative_monitor_coordinates() {
    assert!(absolute(-1920, -1920, 3840).unwrap() >= 0);
    assert!(absolute(1919, -1920, 3840).unwrap() < 65536);
    assert!(absolute(1920, -1920, 3840).is_err());
    assert!(absolute(i32::MIN, 1, 2000).is_err());
}
