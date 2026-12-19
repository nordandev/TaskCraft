// Made by Nordan
#![cfg_attr(windows, windows_subsystem = "windows")]

mod engine;
mod icons;
mod import;
mod install;
#[cfg(test)]
mod layout_test;
mod midi;
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod platform;
mod tape;
mod ui;
#[cfg(any(target_os = "linux", test))]
mod wayland_input;

use engine::{Job, Outcome, Session};
use iced::{
    Element, Subscription, Task,
    keyboard::{self, Key, key::Named},
    time, window,
};
use std::{
    path::Path,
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
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .subscription(App::subscription)
        .theme(|app: &App| {
            if app.dark {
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
            ..Default::default()
        })
        .run()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Control {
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
    Theme,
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
    Key(keyboard::Event),
    GlobalPlay(u64, bool),
    MidiHit(midi::Hit),
    Opened(window::Id),
    Scale(window::Id, f32),
    Tick,
}

struct App {
    dark: bool,
    pads: midi::Pads,
    playing_pad: Option<usize>,
    play_key: Option<platform::PlayKey>,
    registration: u64,
    shortcut_busy: bool,
    icons: icons::Icons,
    tape: Arc<Tape>,
    name: String,
    dirty: bool,
    speed: usize,
    repeats: usize,
    session: Option<Session>,
    confirm: Option<Control>,
    focus: Option<Control>,
    notice: String,
    error: bool,
    closing: bool,
}

impl App {
    fn new() -> Self {
        Self {
            dark: true,
            pads: midi::Pads::default(),
            playing_pad: None,
            play_key: None,
            registration: 0,
            shortcut_busy: false,
            icons: icons::Icons::new(1.0),
            tape: Arc::new(Tape::new()),
            name: "No recording".into(),
            dirty: false,
            speed: 3,
            repeats: 0,
            session: None,
            confirm: None,
            focus: None,
            notice: String::new(),
            error: false,
            closing: false,
        }
    }

    fn title(&self) -> String {
        match &self.session {
            Some(s) if s.recording => "TaskCraft  |  Recording  |  F10 to stop".into(),
            Some(_) => "TaskCraft  |  Playing  |  F10 to stop".into(),
            None => "TaskCraft".into(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            keyboard::listen().map(Message::Key),
            iced::event::listen_with(|event, _, id| match event {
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
            subs.push(time::every(Duration::from_millis(40)).map(|_| Message::Tick));
        }
        Subscription::batch(subs)
    }

    fn enabled(&self, c: Control) -> bool {
        use Control::*;
        if self.confirm.is_some() {
            return matches!(c, Cancel | Discard | Close);
        }
        if self.session.is_some() {
            return matches!(c, Stop | Close);
        }
        if self.pads.visible {
            return match c {
                Midi | Theme | Close | Open | Scan => true,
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
            Play | Save => !self.tape.events.is_empty(),
            Slower => self.speed > 0,
            Faster => self.speed + 1 < SPEEDS.len(),
            More => self.repeats + 1 < REPEATS.len(),
            Fewer => self.repeats > 0,
            Open | Record | Theme | Close | Midi => true,
            _ => false,
        }
    }

    fn key(&mut self, event: keyboard::Event) -> Option<Control> {
        use Control::*;
        let keyboard::Event::KeyPressed {
            key,
            modifiers,
            repeat: false,
            ..
        } = event
        else {
            return None;
        };
        match key.as_ref() {
            Key::Named(Named::Tab) => {
                let mut order = vec![
                    Open,
                    Save,
                    Midi,
                    Theme,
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
                    Discard,
                ];
                order.retain(|c| self.enabled(*c));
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
            Key::Named(Named::Enter | Named::Space) => self.focus,
            Key::Named(Named::F8) => Some(Record),
            Key::Named(Named::F9) if modifiers.is_empty() => Some(Play),
            Key::Named(Named::Escape) if self.confirm.is_some() => Some(Cancel),
            Key::Named(Named::Escape) if self.pads.visible => Some(Midi),
            Key::Character("o") if modifiers.control() => Some(Open),
            Key::Character("s") if modifiers.control() => Some(Save),
            _ => None,
        }
    }

    fn release_play_key(&mut self) {
        self.play_key = None;
        self.shortcut_busy = false;
        self.registration = self.registration.wrapping_add(1);
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.handle(message);
        if !self.enabled(Control::Play) {
            if self.play_key.is_some() || self.shortcut_busy {
                self.release_play_key();
            }
            return task;
        }
        if self.play_key.is_some() || self.shortcut_busy {
            return task;
        }
        let (sender, receiver) = iced::futures::channel::oneshot::channel();
        match platform::PlayKey::register(sender) {
            Ok(key) => {
                self.play_key = Some(key);
                let id = self.registration;
                Task::batch([
                    task,
                    Task::perform(receiver, move |r| Message::GlobalPlay(id, r.is_ok())),
                ])
            }
            Err(_) => {
                self.shortcut_busy = true;
                task
            }
        }
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        use Control::*;
        let action = match message {
            Message::MidiHit(hit) => {
                self.pad_hit(hit);
                return Task::none();
            }
            Message::GlobalPlay(id, pressed) => {
                // A previous file or a dismissed dialog may still have a queued notification.
                if id != self.registration || self.play_key.is_none() {
                    return Task::none();
                }
                if !pressed {
                    self.release_play_key();
                    self.shortcut_busy = true;
                    return Task::none();
                }
                Play
            }
            Message::Opened(id) => {
                return window::scale_factor(id).map(move |scale| Message::Scale(id, scale));
            }
            Message::Scale(id, scale) => {
                self.icons = icons::Icons::new(scale);
                return window::set_icon(id, icons::Icons::window(scale));
            }
            Message::Tick => {
                if self
                    .session
                    .as_ref()
                    .is_some_and(|s| s.worker.is_finished())
                {
                    self.finish();
                    if self.closing {
                        self.closing = false;
                        return self.handle(Message::Press(Close));
                    }
                }
                return Task::none();
            }
            Message::Key(event) => {
                let Some(c) = self.key(event) else {
                    return Task::none();
                };
                c
            }
            Message::Press(c) => {
                self.focus = None;
                c
            }
        };
        if !self.enabled(action) {
            return Task::none();
        }
        if let Some(session) = &self.session {
            self.closing |= action == Close;
            session.progress.stop.store(true, Relaxed);
            return Task::none();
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
                self.confirm = Some(action);
                self.focus = Some(Cancel);
                return Task::none();
            }
            Open | Record if dirty => {
                self.confirm = Some(action);
                self.focus = Some(Cancel);
                return Task::none();
            }
            _ => action,
        };
        self.notice.clear();
        self.error = false;
        match action {
            Theme => self.dark = !self.dark,
            Record | Play => {
                self.release_play_key();
                let job = if action == Record {
                    Job::Record
                } else {
                    Job::Play {
                        tape: self.tape.clone(),
                        speed: SPEEDS[self.speed],
                        repeats: REPEATS[self.repeats],
                        pads: None,
                    }
                };
                self.session = Some(Session::start(job));
                self.focus = None;
            }
            Midi | Scan | NextPort | Connect | Learn | Assign | PreviousPad | NextPad | Remove
            | Undo => return self.pad_action(action),
            Save | Open => {
                self.release_play_key();
                let result = if self.pads.visible {
                    self.pad_file(action == Save)
                } else {
                    self.file(action == Save)
                };
                self.pads.reset();
                if let Err(e) = result {
                    self.notice = e.to_string();
                    self.error = true;
                }
            }
            Close => return iced::exit(),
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

    fn file(&mut self, save: bool) -> Result<()> {
        let path = if save {
            rfd::FileDialog::new()
                .add_filter("TaskCraft macro", &["taskcraft"])
                .set_title("Save macro")
                .set_file_name(if self.dirty {
                    "Recording.taskcraft"
                } else {
                    &self.name
                })
                .save_file()
        } else {
            rfd::FileDialog::new()
                .add_filter("Supported macros", &["taskcraft", "rec", "ahk", "mcr"])
                .add_filter("TaskCraft", &["taskcraft"])
                .add_filter("TinyTask", &["rec"])
                .add_filter("AutoHotkey", &["ahk"])
                .add_filter("Jitbit Macro Recorder", &["mcr"])
                .set_title("Open macro")
                .pick_file()
        };
        let Some(path) = path else { return Ok(()) };
        if save {
            self.tape.save(&path)?;
            self.notice = "Macro saved.".into();
        } else {
            self.tape = Arc::new(Tape::open(&path)?);
            self.notice = "Only play macros from people you trust.".into();
        }
        self.name = file_name(&path);
        self.dirty = !save && import::format(&path).is_some();
        Ok(())
    }

    fn finish(&mut self) {
        let session = self.session.take().unwrap();
        self.playing_pad = None;
        self.pads.reset();
        self.focus = None;
        self.notice = match session.worker.join() {
            Ok(Ok(Outcome::Recorded(tape, limited))) if !tape.events.is_empty() => {
                self.tape = Arc::new(tape);
                self.dirty = true;
                self.name = "Unsaved recording".into();
                if limited {
                    "Recording stopped at the size or time limit.".into()
                } else {
                    "F9 plays in any window. Ctrl+S saves the macro.".into()
                }
            }
            Ok(Ok(Outcome::Recorded(..))) => "No input recorded.".into(),
            Ok(Ok(Outcome::Cancelled)) => "Stopped.".into(),
            Ok(Ok(Outcome::Finished)) => "Playback finished.".into(),
            Ok(Err(e)) => {
                self.error = true;
                e
            }
            Err(_) => {
                self.error = true;
                "The session ended unexpectedly.".into()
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
                        pads.output = Some(platform::PadOutput::prepare(absolute)?);
                        self.notice = "MIDI active. Pads play immediately. F10 stops.".into();
                    }
                    pads.visible = false;
                    pads.reset();
                }
                Midi => {
                    pads.visible = true;
                    pads.output = None;
                    if !pads.connected() {
                        pads.scan()?;
                    }
                }
                Scan => pads.scan()?,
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
                    self.notice = format!("Assigned {pad}. Save the set with Ctrl+S.");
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

    fn pad_hit(&mut self, hit: midi::Hit) {
        if self.session.is_some() || self.confirm.is_some() || !self.pads.accepts(&hit) {
            return;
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
            return;
        }
        if !pads.select(hit.pad) {
            return;
        }
        let Some(output) = pads.output.clone() else {
            return;
        };
        let index = pads.selected;
        let tape = pads.bindings[index].tape.clone();
        self.release_play_key();
        self.playing_pad = Some(index);
        self.focus = None;
        self.error = false;
        self.session = Some(Session::start(Job::Play {
            tape,
            speed: SPEEDS[self.speed],
            repeats: 1,
            pads: Some(output),
        }));
    }

    fn pad_file(&mut self, save: bool) -> Result<()> {
        let dialog = rfd::FileDialog::new().add_filter("TaskCraft MIDI set", &["taskpads"]);
        if save {
            if let Some(path) = dialog.set_file_name("Pads.taskpads").save_file() {
                self.pads.save(&path)?;
                self.pads.dirty = false;
                self.notice = "MIDI set saved.".into();
            }
        } else if let Some(path) = dialog.pick_file() {
            self.pads.load(&path)?;
            self.notice = "Set loaded. Only connect if you trust these macros.".into();
        }
        Ok(())
    }

    fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tape::Action;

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
    fn stale_shortcut_does_not_play_a_new_macro() {
        let mut app = App::new();
        Arc::make_mut(&mut app.tape)
            .events
            .push((0, Action::Move(1, 1)));
        let old = app.registration;
        app.release_play_key();
        let _ = app.handle(Message::GlobalPlay(old, true));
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
        let _ = app.update(Message::Press(Control::Faster));
        let _ = app.update(Message::Press(Control::More));
        let _ = app.update(Message::Press(Control::Theme));
        assert!(!app.dark);
        assert_eq!((SPEEDS[app.speed], REPEATS[app.repeats]), (125, 2));
        let _ = app.update(Message::Press(Control::Theme));
        assert!(app.dark);
    }
}
