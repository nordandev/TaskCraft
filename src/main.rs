// Made by Nordan
#![cfg_attr(windows, windows_subsystem = "windows")]

mod clicker;
mod engine;
mod files;
mod icons;
mod import;
mod install;
#[cfg(test)]
mod layout_test;
mod midi;
mod settings;
mod sound;
use settings::{Binding, Editor, Preferences, Shortcut};
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod platform;
mod tape;
mod theme_slider;
mod ui;
mod updates;
#[cfg(any(target_os = "linux", test))]
mod wayland_input;

use engine::{Job, Outcome, Session};
use iced::{
    Element, Subscription, Task,
    keyboard::{self, Key, key::Named},
    time, window,
};
use std::{
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Duration,
};
use tape::Tape;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SPEEDS: &[u32] = &[25, 50, 75, 100, 125, 150, 200, 400, 800];
const REPEATS: &[u32] = &[1, 2, 3, 5, 10, 25, 50, 100, 0];

fn main() -> iced::Result {
    if install::handle() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        // Windows locks the working directory. Let MSI remove the install folder
        // even while the user still has an unsaved recording open.
        if let Some(root) = std::env::var_os("SystemRoot") {
            let _ = std::env::set_current_dir(root);
        }
        platform::init_ui_thread();
    }
    iced::application(App::boot, App::update, App::view)
        .title(App::title)
        .subscription(App::subscription)
        .theme(|app: &App| {
            if app.prefs.dark {
                iced::Theme::Dark
            } else {
                iced::Theme::Light
            }
        })
        .font(&include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf")[..])
        .font(&include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-SemiBold.ttf")[..])
        .default_font(ui::MONO)
        .window(window::Settings {
            size: iced::Size::new(464.0, 296.0),
            resizable: false,
            exit_on_close_request: false,
            position: window::Position::Centered,
            icon: Some(icons::Icons::window(1.0)),
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: if std::env::var_os("APPIMAGE").is_some() {
                    "TaskCraft".into()
                } else {
                    "dev.nordan.TaskCraft".into()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
    Clicker,
    Click,
    PickInput,
    ClickMode,
    ClickRate,
    ClickDelay,
    LessClicks,
    MoreClicks,
    Midi,
    Scan,
    NextPort,
    Connect,
    Learn,
    Assign,
    PreviousPad,
    NextPad,
    Remove,
    Undo,
    Open,
    Save,
    Clear,
    Settings,
    Theme(bool),
    Source,
    AutoTrim,
    Sounds,
    RecordDelay,
    Updates,
    Allow,
    Release,
    Bind(Binding),
    Defaults,
    Apply,
    Record,
    Play,
    Stop,
    Slower,
    Faster,
    Fewer,
    More,
    Cancel,
    Discard,
    Close,
}

#[derive(Clone, Debug)]
enum Message {
    Press(Control),
    PointerPressed(Option<iced::mouse::Button>),
    Rate(u8),
    SaveRate,
    Key(Key, keyboard::Modifiers),
    Global(u64, Binding, bool),
    Checked(u64, updates::Status),
    MidiHit(midi::Hit),
    MidiScanned(midi::Scan),
    Finished(Arc<std::result::Result<Outcome, String>>),
    FileDone(std::result::Result<Option<files::Change>, String>),
    Opened(window::Id),
    Scale(window::Id, f32),
    Slide(u16),
    Settle,
    Frame(time::Instant),
    RefreshProgress,
}

struct App {
    window: Option<window::Id>,
    prefs: Preferences,
    editor: Option<Editor>,
    pads: midi::Pads,
    playing_pad: Option<usize>,
    playback_output: Option<platform::PadOutput>,
    keys: [Option<std::result::Result<platform::GlobalKey, ()>>; Binding::ALL.len()],
    clicker_open: bool,
    picking_input: bool,
    registration: u64,
    updates: updates::Status,
    check_id: u64,
    icons: icons::Icons,
    tape: Arc<Tape>,
    name: String,
    dirty: bool,
    file_busy: bool,
    speed: usize,
    repeats: usize,
    session: Option<Session>,
    confirm: Option<Control>,
    focus: Option<Control>,
    tab_navigation: bool,
    notice: String,
    error: bool,
    closing: bool,
}

// Dropping the sender on a spawn failure or panic wakes the receiver with an error.
fn background<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> iced::futures::channel::oneshot::Receiver<T> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    let _ = std::thread::Builder::new().spawn(move || {
        let _ = tx.send(work());
    });
    rx
}

fn combine(a: Task<Message>, b: Task<Message>) -> Task<Message> {
    match (a.units(), b.units()) {
        (0, _) => b,
        (_, 0) => a,
        _ => Task::batch([a, b]),
    }
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let mut app = Self::with_preferences(Preferences::load());
        // A zero-delay shortcut can run before Wayland discovers a newly created device.
        if app.prefs.clicker.delay == 0 {
            let _ = app.output().prepare(false);
        }
        #[cfg(windows)]
        if std::env::args_os().nth(1).is_some_and(|arg| arg == "--update-failed") {
            app.update_failed();
            return (app, Task::none());
        }
        let check = app.sync_updates();
        (app, check)
    }

    fn with_preferences(prefs: Result<Preferences>) -> Self {
        let mut app = Self::new();
        match prefs {
            Ok(prefs) => app.prefs = prefs,
            Err(_) => {
                app.prefs.check_updates = false;
                app.notice = "Could not read settings. Update checks are off.".into();
                app.error = true;
            }
        }
        app
    }

    fn new() -> Self {
        Self {
            window: None,
            prefs: Preferences::default(),
            editor: None,
            pads: midi::Pads::default(),
            playing_pad: None,
            playback_output: None,
            keys: Default::default(),
            clicker_open: false,
            picking_input: false,
            registration: 0,
            updates: updates::Status::Off,
            check_id: 0,
            icons: icons::Icons::new(1.0),
            tape: Arc::new(Tape::new()),
            name: "No recording".into(),
            dirty: false,
            file_busy: false,
            speed: 3,
            repeats: 0,
            session: None,
            confirm: None,
            focus: None,
            tab_navigation: false,
            notice: String::new(),
            error: false,
            closing: false,
        }
    }

    fn title(&self) -> String {
        let stop = self.prefs.key(Binding::Stop);
        match &self.session {
            Some(_) if self.clicker_open => format!("TaskCraft  |  Auto clicker  |  {stop} to stop"),
            Some(s) if s.recording => format!("TaskCraft  |  Recording  |  {stop} to stop"),
            Some(_) => format!("TaskCraft  |  Playing  |  {stop} to stop"),
            None => "TaskCraft".into(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            iced::event::listen_with(|event, status, id| match event {
                iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key,
                    modifiers,
                    repeat: false,
                    ..
                }) if status == iced::event::Status::Ignored => Some(Message::Key(key, modifiers)),
                iced::Event::Mouse(iced::mouse::Event::ButtonPressed(button)) => {
                    Some(Message::PointerPressed(Some(button)))
                }
                iced::Event::Touch(iced::touch::Event::FingerPressed { .. }) => {
                    Some(Message::PointerPressed(None))
                }
                iced::Event::Window(window::Event::Opened { .. }) => Some(Message::Opened(id)),
                iced::Event::Window(window::Event::Rescaled(scale)) => {
                    Some(Message::Scale(id, scale))
                }
                iced::Event::Window(window::Event::CloseRequested) => {
                    Some(Message::Press(Control::Close))
                }
                _ => None,
            }),
        ];
        if self.session.is_some() {
            subs.push(time::every(Duration::from_millis(40)).map(|_| Message::RefreshProgress));
        }
        if self.editor.as_ref().is_some_and(Editor::moving) {
            subs.push(window::frames().map(Message::Frame));
        }
        Subscription::batch(subs)
    }

    fn enabled(&self, c: Control) -> bool {
        use Control::*;
        if self.file_busy {
            return c == Close;
        }
        if self.confirm.is_some() {
            return matches!(c, Cancel | Discard | Close);
        }
        if self.session.is_some() {
            return matches!(c, Stop | Close);
        }
        if let Some(editor) = &self.editor {
            if editor.consent {
                return matches!(c, Cancel | Allow | Close);
            }
            return matches!(
                c,
                Theme(_)
                    | Source
                    | AutoTrim
                    | Sounds
                    | RecordDelay
                    | Updates
                    | Bind(Binding::Record | Binding::Play | Binding::Stop | Binding::Clicker)
                    | Defaults
                    | Apply
                    | Cancel
                    | Close
            );
        }
        if self.picking_input {
            return c == Close;
        }
        if self.clicker_open {
            return match c {
                Clicker | Click | PickInput | ClickMode | ClickRate | ClickDelay | Settings | Close => true,
                LessClicks => self.prefs.clicker.limit > 0,
                MoreClicks => self.prefs.clicker.limit < *clicker::LIMITS.last().unwrap(),
                _ => false,
            };
        }
        if c == Release {
            return self.prefs.check_updates && self.updates == updates::Status::InstallFailed;
        }
        if self.pads.visible {
            return match c {
                Midi | Settings | Close | Open => true,
                Scan => !self.pads.scanning,
                Save => self.pads.dirty || !self.pads.bindings.is_empty(),
                NextPort => self.pads.ports.len() > 1 && !self.pads.connected(),
                Connect => !self.pads.ports.is_empty(),
                Learn => self.pads.connected() && !self.tape.events.is_empty(),
                Assign => self.pads.pending.is_some(),
                PreviousPad | NextPad => self.pads.bindings.len() > 1,
                Remove => !self.pads.bindings.is_empty(),
                Undo => self.pads.removed.is_some(),
                _ => false,
            };
        }
        match c {
            Play | Save | Clear => !self.tape.events.is_empty(),
            Slower => self.speed > 0,
            Faster => self.speed + 1 < SPEEDS.len(),
            More => self.repeats + 1 < REPEATS.len(),
            Fewer => self.repeats > 0,
            Open | Record | Settings | Close | Midi | Clicker | Click => true,
            _ => false,
        }
    }

    fn key(&mut self, key: Key, modifiers: keyboard::Modifiers) -> Option<Control> {
        use Control::*;
        if self.file_busy {
            return None;
        }
        if self.picking_input {
            if matches!(key, Key::Named(Named::Escape)) {
                self.picking_input = false;
                self.notice.clear();
                self.error = false;
            } else if let Some(target) = clicker::keyboard_target(&key) {
                self.pick_input(target);
            } else {
                self.notice = "Use a letter, digit, arrow, F-key, Space or Enter.".into();
                self.error = true;
            }
            return None;
        }
        if matches!(key, Key::Named(Named::Tab))
            && let Some(editor) = self.editor.as_mut()
        {
            editor.capture = None;
            self.notice.clear();
            self.error = false;
        }
        let shortcut = Shortcut::from_key(&key, modifiers);
        if let Some(editor) = &mut self.editor
            && let Some(binding) = editor.capture
        {
            match key.as_ref() {
                Key::Named(
                    Named::Shift | Named::Alt | Named::Control | Named::Super | Named::Meta,
                ) => return None,
                Key::Named(Named::Escape) => {
                    editor.capture = None;
                    self.notice.clear();
                    self.error = false;
                    return None;
                }
                _ => (),
            }
            let result = shortcut
                .ok_or_else(|| "Use F1-F12, a letter or a number.".into())
                .and_then(|k| self.prefs.assign(binding, k));
            self.error = result.is_err();
            self.notice = match result {
                Ok(()) => {
                    editor.capture = None;
                    String::new()
                }
                Err(e) => e.to_string(),
            };
            return None;
        }
        let binding = shortcut.and_then(|k| self.prefs.find(k));
        if self.editor.is_some() && matches!(key, Key::Named(Named::Escape)) {
            return Some(Cancel);
        }
        match key.as_ref() {
            Key::Named(Named::Tab) => {
                self.tab_navigation = true;
                let mut order = vec![
                    Release,
                    Open,
                    Save,
                    Clear,
                    Clicker,
                    Midi,
                    Settings,
                    Source,
                    Theme(!self.prefs.dark),
                    RecordDelay,
                    Sounds,
                    Updates,
                    AutoTrim,
                    Bind(Binding::Record),
                    Bind(Binding::Play),
                    Bind(Binding::Stop),
                    Bind(Binding::Clicker),
                    Defaults,
                    PickInput,
                    ClickMode,
                    ClickRate,
                    LessClicks,
                    MoreClicks,
                    ClickDelay,
                    Click,
                    NextPort,
                    Scan,
                    Connect,
                    Learn,
                    Assign,
                    PreviousPad,
                    NextPad,
                    Remove,
                    Undo,
                    Record,
                    Play,
                    Stop,
                    Slower,
                    Faster,
                    Fewer,
                    More,
                    Cancel,
                    Apply,
                    Allow,
                    Discard,
                ];
                order.retain(|c| self.enabled(*c) && (*c != Click || self.clicker_open));
                if modifiers.shift() {
                    order.reverse();
                }
                let index = order
                    .iter()
                    .position(|c| Some(*c) == self.focus)
                    .map_or(0, |i| (i + 1) % order.len());
                self.focus = Some(order[index]);
                None
            }
            Key::Named(Named::ArrowLeft | Named::ArrowRight)
                if matches!(self.focus, Some(Theme(_))) =>
            {
                Some(Theme(matches!(key, Key::Named(Named::ArrowLeft))))
            }
            Key::Named(Named::ArrowLeft | Named::ArrowRight) if self.focus == Some(ClickRate) => {
                let delta = if matches!(key, Key::Named(Named::ArrowLeft)) { -1 } else { 1 };
                let rate = self.prefs.clicker.rate.saturating_add_signed(delta);
                self.prefs.clicker.rate = rate.clamp(1, clicker::MAX_RATE);
                self.save_clicker();
                None
            }
            Key::Named(Named::Enter | Named::Space) => self.focus,
            Key::Named(Named::Escape) if self.confirm.is_some() => Some(Cancel),
            _ if self.editor.is_some() || self.confirm.is_some() => None,
            _ => match binding? {
                Binding::Back if self.clicker_open => Some(Clicker),
                Binding::Clicker if matches!(self.keys[Binding::Clicker as usize], Some(Ok(_))) => None,
                Binding::Clicker if self.clicker_open && self.session.is_some() => Some(Stop),
                Binding::Back if !self.pads.visible => None,
                action => Some(action.action()),
            },
        }
    }

    fn release_keys(&mut self) {
        self.keys = Default::default();
        self.registration = self.registration.wrapping_add(1);
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let mut task = combine(self.handle(message), self.advance_update());
        let clicking = self.clicker_open && self.session.is_some();
        if self.closing || !(self.enabled(Control::Click) || clicking) {
            if self.keys.iter().any(Option::is_some) {
                self.release_keys();
            }
            return task;
        }
        for binding in [Binding::Record, Binding::Play, Binding::Clicker] {
            let active = self.enabled(binding.action()) || (clicking && binding == Binding::Clicker);
            if !active || self.keys[binding as usize].is_some() {
                continue;
            }
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            let key = self.prefs.key(binding);
            self.keys[binding as usize] = Some(match platform::GlobalKey::register(sender, key) {
                Ok(key) => {
                    let id = self.registration;
                    let pressed = Task::perform(receiver, move |r| {
                        Message::Global(id, binding, r.is_ok())
                    });
                    task = combine(task, pressed);
                    Ok(key)
                }
                Err(_) => Err(()),
            });
        }
        task
    }

    fn can_update(&self) -> bool {
        self.prefs.check_updates
            && !self.closing
            && !self.file_busy
            && !self.dirty
            && !self.pads.dirty
            && self.session.is_none()
            && self.confirm.is_none()
            && self.editor.is_none()
            && !self.clicker_open
            && !self.pads.learning
            && self.pads.pending.is_none()
    }

    fn advance_update(&mut self) -> Task<Message> {
        use updates::Status;
        if !self.can_update() {
            return Task::none();
        }
        match &self.updates {
            Status::Available(asset) => {
                let download = updates::download(self.check_id, asset.clone());
                self.updates = Status::Downloading;
                return download;
            }
            Status::Ready(package) => {
                let package = Arc::clone(package);
                self.release_keys();
                if package.install().is_ok() {
                    self.closing = true;
                    return iced::exit();
                }
                self.update_failed();
            }
            _ => (),
        }
        Task::none()
    }

    fn update_failed(&mut self) {
        self.updates = updates::Status::InstallFailed;
        self.error = true;
        self.notice = "Update failed. Check your connection and folder permissions.".into();
    }

    fn sync_updates(&mut self) -> Task<Message> {
        self.check_id = self.check_id.wrapping_add(1);
        if self.prefs.check_updates {
            self.updates = updates::Status::Checking;
            updates::check(self.check_id)
        } else {
            self.updates = updates::Status::Off;
            Task::none()
        }
    }

    fn save_clicker(&mut self) {
        self.error = self.prefs.save().is_err();
        self.notice = if self.error {
            "Could not save auto clicker settings.".into()
        } else {
            String::new()
        };
    }

    fn pick_input(&mut self, target: Shortcut) {
        let next = clicker::Options { target, ..self.prefs.clicker };
        if let Err(e) = next.validate(self.prefs.key(Binding::Stop)) {
            self.error = true;
            self.notice = e.to_string();
            return;
        }
        self.prefs.clicker = next;
        self.picking_input = false;
        self.save_clicker();
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        use Control::*;
        let clicked_stop = matches!(message, Message::Press(Stop));
        let action = match message {
            Message::Rate(rate) => {
                if self.enabled(ClickRate) {
                    self.prefs.clicker.rate = rate.clamp(1, clicker::MAX_RATE);
                }
                return Task::none();
            }
            Message::SaveRate => {
                if self.enabled(ClickRate) {
                    self.save_clicker();
                }
                return Task::none();
            }
            Message::Frame(now) => {
                if let Some(editor) = &mut self.editor {
                    editor.step(self.prefs.dark, now);
                }
                return Task::none();
            }
            Message::Slide(x) => {
                if let Some(editor) = &mut self.editor
                    && !editor.consent
                {
                    editor.theme.drag(x);
                    editor.capture = None;
                }
                return Task::none();
            }
            Message::Settle => {
                let Some(dark) = self.editor.as_mut().and_then(|e| e.theme.release()) else {
                    return Task::none();
                };
                Theme(dark)
            }
            Message::MidiHit(hit) => return self.pad_hit(hit),
            Message::MidiScanned(scan) => {
                if let Err(e) = self.pads.scanned(scan)
                    && self.pads.visible
                {
                    self.error = true;
                    self.notice = e.to_string();
                }
                if self.focus.is_some_and(|c| !self.enabled(c)) {
                    self.focus = None;
                }
                return Task::none();
            }
            Message::Checked(id, status) => {
                if self.check_id == id
                    && matches!(self.updates, updates::Status::Checking | updates::Status::Downloading)
                {
                    if status == updates::Status::InstallFailed {
                        self.update_failed();
                    } else {
                        self.updates = status;
                    }
                }
                return Task::none();
            }
            Message::Global(id, binding, pressed) => {
                // A previous file or a dismissed dialog may still have a queued notification.
                if id != self.registration || !matches!(self.keys[binding as usize], Some(Ok(_))) {
                    return Task::none();
                }
                if !pressed {
                    self.keys[binding as usize] = Some(Err(()));
                    return Task::none();
                }
                if binding == Binding::Clicker && self.clicker_open && self.session.is_some() {
                    self.release_keys();
                    Stop
                } else {
                    binding.action()
                }
            }
            Message::Opened(id) => {
                self.window = Some(id);
                let scale = window::scale_factor(id).map(move |scale| Message::Scale(id, scale));
                #[cfg(windows)]
                let scale = Task::batch([scale, window::run(id, platform::set_taskbar_icon).discard()]);
                return scale;
            }
            Message::Scale(id, scale) => {
                self.icons = icons::Icons::new(scale);
                return window::set_icon(id, icons::Icons::window(scale));
            }
            // The view reads progress from the worker. Finished arrives separately.
            Message::RefreshProgress => return Task::none(),
            Message::Finished(result) => {
                self.finish(Arc::unwrap_or_clone(result));
                return self.resume_close();
            }
            Message::FileDone(result) => {
                self.finish_file(result);
                return self.resume_close();
            }
            Message::Key(key, modifiers) => {
                let Some(c) = self.key(key, modifiers) else {
                    return Task::none();
                };
                c
            }
            Message::PointerPressed(button) => {
                self.tab_navigation = false;
                self.focus = None;
                if let Some(key) = button.and_then(Shortcut::from_mouse) {
                    if self.picking_input {
                        self.pick_input(key);
                    } else if let Some(editor) = &mut self.editor
                        && editor.capture == Some(Binding::Clicker)
                        && matches!(key.vk, 4..=6)
                    {
                        let result = self.prefs.assign(Binding::Clicker, key);
                        self.error = result.is_err();
                        self.notice = match result {
                            Ok(()) => {
                                editor.capture = None;
                                String::new()
                            }
                            Err(e) => e.to_string(),
                        };
                    }
                }
                return Task::none();
            }
            Message::Press(c) => {
                self.focus = None;
                c
            }
        };
        if !self.enabled(action) {
            return Task::none();
        }
        if self.file_busy {
            self.closing = true;
            self.notice = "TaskCraft will close when the file operation finishes.".into();
            return Task::none();
        }
        if let Some(session) = &self.session {
            self.closing |= action == Close;
            if clicked_stop {
                session.progress.stop_click.store(true, Relaxed);
            }
            session
                .progress
                .stop
                .store(true, std::sync::atomic::Ordering::Release);
            return Task::none();
        }
        if let Some(editor) = &mut self.editor {
            self.notice.clear();
            self.error = false;
            match action {
                Theme(dark) => {
                    editor.theme.settle(dark);
                    self.focus = Some(Theme(!dark));
                    self.prefs.dark = dark;
                    editor.capture = None;
                }
                Source | AutoTrim | Sounds | RecordDelay | Updates => {
                    editor.capture = None;
                    self.focus = Some(action);
                    match action {
                        Source => self.prefs.source = self.prefs.source.next(),
                        AutoTrim => self.prefs.auto_trim ^= true,
                        Sounds => self.prefs.sounds ^= true,
                        RecordDelay => self.prefs.record_delay ^= true,
                        _ if self.prefs.check_updates => self.prefs.check_updates = false,
                        _ => {
                            editor.consent = true;
                            self.focus = Some(Cancel);
                        }
                    }
                }
                Allow | Cancel if editor.consent => {
                    self.prefs.check_updates = action == Allow;
                    editor.consent = false;
                    self.focus = Some(Updates);
                }
                Bind(binding) => {
                    editor.capture = (editor.capture != Some(binding)).then_some(binding);
                    self.focus = Some(action);
                }
                Defaults => {
                    let checks = self.prefs.check_updates;
                    self.prefs = Preferences::default();
                    self.prefs.check_updates = checks;
                    editor.theme.settle(self.prefs.dark);
                    editor.capture = None;
                }
                Apply => {
                    if self.prefs != editor.original && self.prefs.save().is_err() {
                        self.notice = "Could not save settings. Check folder permissions.".into();
                        self.error = true;
                        return Task::none();
                    }
                    let changed = self.prefs.check_updates != editor.original.check_updates;
                    self.editor = None;
                    self.focus = Some(Settings);
                    if changed {
                        return self.sync_updates();
                    }
                }
                Cancel | Close => {
                    self.prefs = editor.original;
                    self.editor = None;
                    self.focus = Some(Settings);
                }
                _ => (),
            }
            if action != Close {
                if let Some(editor) = &mut self.editor {
                    editor.sync_switches(self.prefs);
                }
                return Task::none();
            }
        }
        let dirty = if self.pads.visible {
            self.pads.dirty
        } else {
            self.dirty
        };
        let action = match action {
            Cancel => {
                self.confirm = None;
                self.focus = None;
                return Task::none();
            }
            Discard => {
                self.focus = None;
                self.confirm.take().unwrap()
            }
            Close if self.dirty || self.pads.dirty => {
                self.picking_input = false;
                self.confirm = Some(action);
                self.focus = Some(Cancel);
                return Task::none();
            }
            Open | Record | Clear if dirty => {
                self.confirm = Some(action);
                self.focus = Some(Cancel);
                return Task::none();
            }
            _ => action,
        };
        self.notice.clear();
        self.error = false;
        match action {
            Release => return self.sync_updates(),
            Clicker => {
                self.release_keys();
                self.clicker_open ^= true;
                if self.clicker_open {
                    // Give Wayland time to discover the devices before a zero-delay click.
                    let _ = self.output().prepare(false);
                } else if self.tape.events.is_empty() && self.prefs.clicker.delay != 0 {
                    self.playback_output = None;
                }
                self.focus = None;
            }
            PickInput => {
                self.picking_input = true;
                self.focus = None;
            }
            ClickMode => {
                self.prefs.clicker.double ^= true;
                self.save_clicker();
            }
            ClickDelay => {
                self.prefs.clicker.delay = match self.prefs.clicker.delay {
                    0 => 1,
                    1 => 3,
                    3 => 5,
                    _ => 0,
                };
                self.save_clicker();
            }
            LessClicks | MoreClicks => {
                let index = clicker::LIMITS.iter().position(|&n| n == self.prefs.clicker.limit).unwrap();
                let next = if action == LessClicks { index - 1 } else { index + 1 };
                self.prefs.clicker.limit = clicker::LIMITS[next];
                self.save_clicker();
            }
            Click => {
                self.clicker_open = true;
                let job = Job::Click(self.prefs.clicker, self.output().clone());
                return self.start(job, false);
            }
            Settings => {
                self.editor = Some(Editor::new(self.prefs));
                self.focus = None;
            }
            Record | Play => {
                let job = if action == Record {
                    Job::Record {
                        delay: self.prefs.record_delay,
                        source: self.prefs.source,
                        auto_trim: self.prefs.auto_trim,
                    }
                } else {
                    Job::Play {
                        tape: self.tape.clone(),
                        speed: SPEEDS[self.speed],
                        repeats: REPEATS[self.repeats],
                        midi: false,
                        output: self.playback_output.clone(),
                    }
                };
                return self.start(job, self.prefs.sounds);
            }
            Midi | Scan | NextPort | Connect | Learn | Assign | PreviousPad | NextPad | Remove
            | Undo => return self.pad_action(action),
            Clear => {
                self.release_keys();
                if self.prefs.clicker.delay != 0 {
                    self.playback_output = None;
                }
                self.tape = Arc::new(Tape::new());
                self.name = "No recording".into();
                self.dirty = false;
            }
            Save | Open => return self.file(action == Save),
            Close => {
                // Release the global shortcuts before Iced shuts down its event loop.
                self.closing = true;
                return iced::exit();
            }
            Slower => self.speed -= 1,
            Faster => self.speed += 1,
            Fewer => self.repeats -= 1,
            More => self.repeats += 1,
            _ => (),
        }
        if self.focus.is_some_and(|c| !self.enabled(c)) {
            self.focus = None;
        }
        Task::none()
    }

    fn output(&mut self) -> &platform::PadOutput {
        self.playback_output
            .get_or_insert_with(|| self.pads.output.clone().unwrap_or_default())
    }

    fn prepare_playback(&mut self) {
        // Wayland needs time to discover the virtual devices before the first event.
        // If access fails, Play retries and reports the error in the recorder.
        let absolute = self.tape.absolute_pointer();
        let _ = self.output().prepare(absolute);
    }

    fn start(&mut self, job: Job, sounds: bool) -> Task<Message> {
        self.release_keys();
        self.focus = None;
        let (session, done) = Session::start(job, self.prefs.key(Binding::Stop), sounds);
        self.session = Some(session);
        done
    }

    fn resume_close(&mut self) -> Task<Message> {
        if std::mem::take(&mut self.closing) {
            self.handle(Message::Press(Control::Close))
        } else {
            Task::none()
        }
    }

    fn finish(&mut self, result: std::result::Result<Outcome, String>) {
        self.session = None;
        self.playing_pad = None;
        self.pads.reset();
        self.focus = None;
        self.notice = match result {
            Ok(Outcome::Clicked(1)) => "1 repeat completed.".into(),
            Ok(Outcome::Clicked(count)) => format!("{count} repeats completed."),
            Ok(Outcome::Recorded(tape, limited)) if !tape.events.is_empty() => {
                self.tape = Arc::new(tape);
                self.prepare_playback();
                self.dirty = true;
                self.name = "Unsaved recording".into();
                if limited {
                    "Recording stopped at the size or time limit.".into()
                } else {
                    format!(
                        "{} plays in any window. {} saves the macro.",
                        self.prefs.key(Binding::Play),
                        self.prefs.key(Binding::Save)
                    )
                }
            }
            Ok(Outcome::Recorded(..)) => "No input recorded.".into(),
            Ok(Outcome::Cancelled) => "Stopped.".into(),
            Ok(Outcome::Finished) => "Playback finished.".into(),
            Err(e) => {
                self.error = true;
                e
            }
        };
    }

    fn pad_action(&mut self, action: Control) -> Task<Message> {
        use Control::*;
        self.focus = None;
        let result = (|| -> Result<Task<Message>> {
            let pads = &mut self.pads;
            match action {
                Midi if pads.visible => {
                    if pads.connected() && !pads.bindings.is_empty() {
                        let absolute = pads.bindings.iter().any(|b| b.tape.absolute_pointer());
                        let output = self.playback_output.clone().unwrap_or_default();
                        output.prepare(absolute)?;
                        pads.output = Some(output);
                        self.notice = format!(
                            "MIDI active. Pads play immediately. {} stops.",
                            self.prefs.key(Binding::Stop)
                        );
                    }
                    pads.visible = false;
                    pads.reset();
                }
                Midi => {
                    pads.visible = true;
                    pads.output = None;
                    // A scan still running from an earlier open is reused.
                    if !pads.connected() && !pads.scanning {
                        return Ok(Task::perform(pads.scan(), Message::MidiScanned));
                    }
                }
                Scan => return Ok(Task::perform(pads.scan(), Message::MidiScanned)),
                NextPort => pads.port = (pads.port + 1) % pads.ports.len(),
                Connect if pads.connected() => pads.disconnect(),
                Connect => return Ok(Task::run(pads.connect()?, Message::MidiHit)),
                Learn => {
                    let start = !pads.learning && pads.pending.is_none();
                    pads.reset();
                    pads.learning = start;
                }
                Assign => {
                    let pad = pads.pending.ok_or("Press a pad first.")?;
                    pads.assign(midi::Binding {
                        pad,
                        name: self.name.clone(),
                        tape: self.tape.clone(),
                    })?;
                    self.notice = format!(
                        "Assigned {pad}. Save the set with {}.",
                        self.prefs.key(Binding::Save)
                    );
                }
                PreviousPad | NextPad => {
                    let len = pads.bindings.len();
                    pads.selected =
                        (pads.selected + if action == NextPad { 1 } else { len - 1 }) % len;
                    pads.reset();
                }
                Remove => pads.remove(),
                Undo => {
                    if let Some(binding) = pads.removed.take() {
                        pads.assign(binding)?;
                    }
                }
                _ => (),
            }
            Ok(Task::none())
        })();
        result.unwrap_or_else(|e| {
            self.error = true;
            self.notice = e.to_string();
            Task::none()
        })
    }

    fn pad_hit(&mut self, hit: midi::Hit) -> Task<Message> {
        if self.file_busy
            || self.clicker_open
            || self.editor.is_some()
            || self.session.is_some()
            || self.confirm.is_some()
            || !self.pads.accepts(&hit)
        {
            return Task::none();
        }
        let pads = &mut self.pads;
        if pads.visible {
            self.error = false;
            if pads.learning {
                pads.learning = false;
                pads.pending = Some(hit.pad);
                self.notice = format!("{} selected. Confirm the assignment.", hit.pad);
            } else if pads.pending.is_none() {
                self.notice = if pads.select(hit.pad) {
                    format!("{} selected.", hit.pad)
                } else {
                    format!("{} has no macro. Use Learn to assign one.", hit.pad)
                };
            }
            return Task::none();
        }
        if !pads.select(hit.pad) {
            return Task::none();
        }
        let Some(output) = pads.output.clone() else {
            return Task::none();
        };
        let index = pads.selected;
        let tape = pads.bindings[index].tape.clone();
        self.playing_pad = Some(index);
        self.error = false;
        self.start(
            Job::Play {
                tape,
                speed: SPEEDS[self.speed],
                repeats: 1,
                midi: true,
                output: Some(output),
            },
            false,
        )
    }

    fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tape::Action;

    #[test]
    fn unreadable_preferences_keep_update_checks_off() {
        let app = App::with_preferences(Err("Invalid settings".into()));
        assert!(app.error);
        assert!(!app.prefs.check_updates);
        assert!(App::with_preferences(Ok(Preferences::default())).prefs.check_updates);
    }

    #[test]
    fn recording_options_can_be_cancelled_and_reset_without_enabling_updates() {
        use Control::*;
        use settings::InputSource;
        let mut app = App::new();
        app.prefs.check_updates = false;
        let original = app.prefs;
        let press = |app: &mut App, c| {
            let _ = app.handle(Message::Press(c));
        };
        press(&mut app, Settings);
        for source in [InputSource::Keyboard, InputSource::Mouse, InputSource::Both] {
            press(&mut app, Source);
            assert_eq!(app.prefs.source, source);
        }
        press(&mut app, AutoTrim);
        assert!(!app.prefs.auto_trim);
        assert!(!app.prefs.sounds);
        press(&mut app, Sounds);
        assert!(app.prefs.sounds);
        press(&mut app, Defaults);
        assert_eq!(app.prefs, original);
        press(&mut app, Source);
        press(&mut app, AutoTrim);
        press(&mut app, Sounds);
        press(&mut app, Cancel);
        assert_eq!(app.prefs, original);
    }

    #[test]
    fn switches_follow_preferences_and_reset_without_moving_on_open() {
        use Control::*;
        let mut app = App::new();
        let _ = app.handle(Message::Press(Settings));
        let editor = app.editor.as_ref().unwrap();
        assert!(!editor.moving());
        assert_eq!(editor.switch_position(Sounds), 0.0);
        assert_eq!(editor.switch_position(RecordDelay), 0.0);
        for control in [RecordDelay, AutoTrim, Sounds, Updates] {
            let _ = app.handle(Message::Press(control));
        }
        let later = time::Instant::now() + Duration::from_secs(1);
        let _ = app.handle(Message::Frame(later));
        let editor = app.editor.as_ref().unwrap();
        assert_eq!(editor.switch_position(AutoTrim), 0.0);
        for control in [RecordDelay, Sounds] {
            assert_eq!(editor.switch_position(control), 1.0);
        }
        assert_eq!(editor.switch_position(Updates), 0.0);
        let _ = app.handle(Message::Press(Defaults));
        let _ = app.handle(Message::Frame(later + Duration::from_secs(1)));
        let editor = app.editor.as_ref().unwrap();
        assert_eq!(editor.switch_position(Sounds), 0.0);
        assert_eq!(editor.switch_position(Updates), 0.0);
        assert!(!editor.moving());
    }

    #[test]
    fn record_delay_and_update_consent_are_separate_unsaved_changes() {
        use Control::*;
        let mut app = App::new();
        assert!(app.enabled(Record));
        let press = |app: &mut App, c| {
            let _ = app.handle(Message::Press(c));
        };
        press(&mut app, Settings);
        assert!(!app.enabled(Record));
        press(&mut app, RecordDelay);
        assert!(app.prefs.record_delay);
        assert!(app.prefs.check_updates);
        press(&mut app, Updates);
        assert!(!app.prefs.check_updates);
        press(&mut app, Updates);
        assert!(!app.prefs.check_updates && !app.enabled(Apply));
        press(&mut app, Cancel);
        assert!(!app.prefs.check_updates);
        press(&mut app, Updates);
        press(&mut app, Allow);
        assert!(app.prefs.check_updates);
        assert_eq!(app.updates, updates::Status::Off);
        press(&mut app, Cancel);
        assert_eq!(app.prefs, Preferences::default());
        app.prefs.check_updates = false;
        let _ = app.sync_updates();
        let _ = app.handle(Message::Checked(0, updates::Status::Current));
        assert_eq!(app.updates, updates::Status::Off);
    }

    #[test]
    fn automatic_updates_wait_for_idle_and_saved_changes() {
        let mut app = App::new();
        assert!(app.can_update());
        app.dirty = true;
        assert!(!app.can_update());
        app.dirty = false;
        app.pads.dirty = true;
        assert!(!app.can_update());
        app.pads.dirty = false;
        let _ = app.handle(Message::Press(Control::Settings));
        assert!(!app.can_update());
        let _ = app.handle(Message::Press(Control::Cancel));
        assert!(app.can_update());
        app.session = Some(Session {
            progress: Default::default(),
            started: time::Instant::now(),
            recording: true,
            countdown: false,
        });
        assert!(!app.can_update());
        app.session.as_mut().unwrap().recording = false;
        assert!(!app.can_update());
        let _ = app.handle(Message::Finished(Arc::new(Ok(Outcome::Finished))));
        assert!(app.can_update());
        app.updates = updates::Status::Downloading;
        let id = app.check_id;
        app.prefs.check_updates = false;
        let _ = app.sync_updates();
        let _ = app.handle(Message::Checked(id, updates::Status::InstallFailed));
        assert_eq!(app.updates, updates::Status::Off);
        assert!(!app.can_update());
    }

    #[test]
    fn closing_during_recording_waits_for_unsaved_input() {
        let mut app = App::new();
        app.session = Some(Session {
            progress: Default::default(),
            started: time::Instant::now(),
            recording: true,
            countdown: false,
        });
        let _ = app.handle(Message::Press(Control::Close));
        assert!(app.closing && app.session.as_ref().unwrap().progress.stop.load(Relaxed));
        let mut tape = Tape::new();
        tape.events.push((0, Action::Button(1, true)));
        let result = Ok(Outcome::Recorded(tape, false));
        let _ = app.handle(Message::Finished(Arc::new(result)));
        assert!(app.session.is_none() && !app.closing && app.dirty);
        assert_eq!(app.confirm, Some(Control::Close));
        let _ = app.handle(Message::Press(Control::Cancel));
        assert!(app.enabled(Control::Save));
        assert_eq!(app.tape.events.len(), 1);
    }

    #[test]
    fn play_requires_a_macro_and_no_confirmation() {
        let mut app = App::new();
        assert!(!app.enabled(Control::Play));
        Arc::make_mut(&mut app.tape)
            .events
            .push((0, Action::Move(1, 1)));
        assert!(app.enabled(Control::Play));
        app.confirm = Some(Control::Record);
        assert!(!app.enabled(Control::Play));
    }

    #[test]
    fn clear_resets_the_recorder_and_keeps_midi_bindings() {
        use Control::*;
        let mut app = App::new();
        assert!(!app.enabled(Clear));
        let tape = Arc::make_mut(&mut app.tape);
        tape.duration_ms = 80;
        tape.events.push((80, Action::Move(1, 1)));
        app.name = "Example.taskcraft".into();
        app.notice = "Macro saved.".into();
        app.pads.bindings.push(midi::Binding {
            pad: serde_json::from_str(r#"{"channel":1,"cc":false,"number":60}"#).unwrap(),
            name: app.name.clone(),
            tape: app.tape.clone(),
        });
        app.pads.dirty = true;
        app.pads.visible = true;
        assert!(!app.enabled(Clear));
        app.pads.visible = false;
        app.keys[Binding::Play as usize] = Some(Err(()));
        let _ = app.handle(Message::Press(Clear));
        assert!(app.confirm.is_none());
        assert!(app.keys[Binding::Play as usize].is_none());
        assert_eq!(app.name, "No recording");
        assert_eq!(app.tape.duration_ms, 0);
        assert!(app.tape.events.is_empty() && app.notice.is_empty());
        assert!(!app.enabled(Play) && !app.enabled(Save) && !app.enabled(Clear));
        assert!(app.enabled(Record));
        assert!(app.pads.dirty);
        assert_eq!(app.pads.bindings[0].tape.events.len(), 1);
    }

    #[test]
    fn clear_requires_confirmation_for_unsaved_recordings() {
        use Control::*;
        let mut app = App::new();
        Arc::make_mut(&mut app.tape)
            .events
            .push((0, Action::Move(1, 1)));
        app.dirty = true;
        app.name = "Unsaved recording".into();
        let _ = app.handle(Message::Press(Clear));
        assert_eq!(app.confirm, Some(Clear));
        assert_eq!(app.focus, Some(Cancel));
        let _ = app.handle(Message::Press(Cancel));
        assert!(app.dirty && app.enabled(Play));
        assert_eq!(app.name, "Unsaved recording");
        let _ = app.handle(Message::Press(Clear));
        let _ = app.handle(Message::Press(Discard));
        assert!(!app.dirty && app.confirm.is_none());
        assert!(app.tape.events.is_empty());
    }

    #[test]
    fn clearing_a_macro_keeps_output_ready_only_for_zero_delay_clicks() {
        for delay in [0, 1] {
            let mut app = App::new();
            app.prefs.clicker.delay = delay;
            app.playback_output = Some(Default::default());
            Arc::make_mut(&mut app.tape)
                .events
                .push((0, Action::Button(1, true)));
            let _ = app.handle(Message::Press(Control::Clear));
            assert!(app.tape.events.is_empty());
            assert_eq!(app.playback_output.is_some(), delay == 0);
            app.clicker_open = true;
            app.playback_output = Some(Default::default());
            let _ = app.handle(Message::Press(Control::Clicker));
            assert_eq!(app.playback_output.is_some(), delay == 0);
        }
    }

    #[test]
    fn stale_shortcut_does_not_play_a_new_macro() {
        let mut app = App::new();
        Arc::make_mut(&mut app.tape)
            .events
            .push((0, Action::Move(1, 1)));
        let old = app.registration;
        app.release_keys();
        let _ = app.handle(Message::Global(old, Binding::Play, true));
        assert!(app.session.is_none());
    }

    #[test]
    fn pad_editor_guards_playback_and_unsaved_sets() {
        let mut app = App::new();
        app.pads.visible = true;
        app.pads.dirty = true;
        assert!(app.enabled(Control::Save));
        assert!(!app.enabled(Control::Play));
        assert!(!app.enabled(Control::Record));
        assert!(!app.enabled(Control::Learn));
        let _ = app.handle(Message::Press(Control::Open));
        assert_eq!(app.confirm, Some(Control::Open));
        let _ = app.handle(Message::Press(Control::Cancel));
        let _ = app.handle(Message::Press(Control::Midi));
        let _ = app.handle(Message::Press(Control::Close));
        assert_eq!(app.confirm, Some(Control::Close));
    }

    #[test]
    fn theme_switch_preserves_speed_and_repeat_count() {
        let mut app = App::new();
        let _ = app.handle(Message::Press(Control::Faster));
        let _ = app.handle(Message::Press(Control::More));
        let _ = app.handle(Message::Press(Control::Settings));
        let _ = app.handle(Message::Press(Control::Theme(false)));
        assert!(!app.prefs.dark);
        assert_eq!((SPEEDS[app.speed], REPEATS[app.repeats]), (125, 2));
        let _ = app.handle(Message::Press(Control::Cancel));
        assert!(app.prefs.dark);
    }
}
