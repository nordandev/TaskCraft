// Made by Nordan
use crate::{App, Binding, Message, Result, Shortcut, Tape, background, import, midi};
use iced::{Task, window};
use rfd::FileDialog;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

enum FileJob {
    OpenMacro(Shortcut),
    SaveMacro(Arc<Tape>, String),
    OpenPads,
    SavePads(Vec<midi::Binding>),
}

#[derive(Clone, Debug)]
pub enum Change {
    Opened(Arc<Tape>, String, bool),
    Saved(String),
    PadsOpened(Vec<midi::Binding>),
    PadsSaved,
}

impl FileJob {
    fn choose(&self, dialog: FileDialog) -> Option<PathBuf> {
        match self {
            Self::OpenMacro(_) => dialog
                .add_filter("Supported macros", &["taskcraft", "rec", "ahk", "mcr"])
                .add_filter("TaskCraft", &["taskcraft"])
                .add_filter("TinyTask", &["rec"])
                .add_filter("AutoHotkey", &["ahk"])
                .add_filter("Jitbit Macro Recorder", &["mcr"])
                .set_title("Open macro")
                .pick_file(),
            Self::SaveMacro(_, name) => dialog
                .add_filter("TaskCraft macro", &["taskcraft"])
                .set_title("Save macro")
                .set_file_name(name)
                .save_file(),
            Self::OpenPads => dialog
                .add_filter("TaskCraft MIDI set", &["taskpads"])
                .pick_file(),
            Self::SavePads(_) => dialog
                .add_filter("TaskCraft MIDI set", &["taskpads"])
                .set_file_name("Pads.taskpads")
                .save_file(),
        }
    }

    fn run(self, dialog: FileDialog) -> Result<Option<Change>> {
        self.choose(dialog)
            .map(|path| self.apply(&path))
            .transpose()
    }

    fn apply(self, path: &Path) -> Result<Change> {
        let name = || {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .replace(char::is_control, " ")
        };
        Ok(match self {
            Self::OpenMacro(stop) => Change::Opened(
                Arc::new(Tape::open(path, stop)?),
                name(),
                import::format(path).is_some(),
            ),
            Self::SaveMacro(tape, _) => {
                tape.save(path)?;
                Change::Saved(name())
            }
            Self::OpenPads => Change::PadsOpened(midi::load(path)?),
            Self::SavePads(bindings) => {
                midi::save(path, &bindings)?;
                Change::PadsSaved
            }
        })
    }
}

impl App {
    pub fn file(&mut self, save: bool) -> Task<Message> {
        self.release_keys();
        self.file_busy = true;
        self.focus = None;
        self.notice = if save { "Saving…" } else { "Opening…" }.into();
        let job = match (self.pads.visible, save) {
            (true, false) => FileJob::OpenPads,
            (true, true) => FileJob::SavePads(self.pads.bindings.clone()),
            (false, false) => FileJob::OpenMacro(self.prefs.key(Binding::Stop)),
            (false, true) => {
                let name = if self.dirty {
                    "Recording.taskcraft".into()
                } else {
                    self.name.clone()
                };
                FileJob::SaveMacro(self.tape.clone(), name)
            }
        };
        let start = move |dialog| background(move || job.run(dialog).map_err(|e| e.to_string()));
        // Keep the owner alive until FileDone, including while a close request is pending.
        let worker = match self.window {
            Some(id) => window::run(id, move |parent| {
                start(FileDialog::new().set_parent(parent))
            }),
            None => Task::done(start(FileDialog::new())),
        };
        worker.then(|result| {
            Task::perform(result, |r| {
                Message::FileDone(r.unwrap_or_else(|_| Err("The file operation failed.".into())))
            })
        })
    }

    pub fn finish_file(&mut self, result: std::result::Result<Option<Change>, String>) {
        self.file_busy = false;
        self.pads.reset();
        self.error = result.is_err();
        self.notice = match result {
            Ok(Some(Change::Opened(tape, name, imported))) => {
                self.tape = tape;
                self.name = name;
                self.dirty = imported;
                self.prepare_playback();
                "Only play macros from people you trust.".into()
            }
            Ok(Some(Change::Saved(name))) => {
                self.name = name;
                self.dirty = false;
                "Macro saved.".into()
            }
            Ok(Some(Change::PadsOpened(bindings))) => {
                self.pads.replace(bindings);
                "Set loaded. Only connect if you trust these macros.".into()
            }
            Ok(Some(Change::PadsSaved)) => {
                self.pads.dirty = false;
                "MIDI set saved.".into()
            }
            Ok(None) => String::new(),
            Err(message) => {
                self.closing = false;
                message
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Control, keyboard, tape::Action};

    #[test]
    fn closing_waits_for_the_save_and_preserves_a_failed_recording() {
        let mut app = App::new();
        app.file_busy = true;
        assert!(!app.can_update());
        app.dirty = true;
        Arc::make_mut(&mut app.tape)
            .events
            .push((0, Action::Button(1, true)));
        for control in [
            Control::Record,
            Control::Save,
            Control::Open,
            Control::Play,
            Control::Clear,
        ] {
            assert!(!app.enabled(control));
        }
        let _ = app.handle(Message::Key(
            keyboard::Key::Named(keyboard::key::Named::Tab),
            keyboard::Modifiers::empty(),
        ));
        assert_eq!(app.focus, None);
        let _ = app.handle(Message::Press(Control::Close));
        assert!(app.closing && app.confirm.is_none());
        let _ = app.handle(Message::FileDone(Err("Write failed.".into())));
        assert!(app.dirty && app.error && app.enabled(Control::Save));
        assert!(!app.closing && !app.file_busy);
        assert_eq!(app.notice, "Write failed.");

        app.file_busy = true;
        let _ = app.handle(Message::Press(Control::Close));
        let _ = app.handle(Message::FileDone(Ok(None)));
        assert_eq!(app.confirm, Some(Control::Close));
        assert!(app.dirty);
        let _ = app.handle(Message::Press(Control::Cancel));

        app.file_busy = true;
        let _ = app.handle(Message::Press(Control::Close));
        let saved = Change::Saved("Macro.taskcraft".into());
        let exit = app.handle(Message::FileDone(Ok(Some(saved))));
        assert!(exit.units() > 0 && app.closing);
        assert!(!app.dirty && !app.file_busy);
        assert_eq!(app.name, "Macro.taskcraft");
    }

    #[test]
    fn imported_macros_need_saving_and_failed_imports_keep_the_previous_tape() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.ahk");
        std::fs::write(&path, "Send a").unwrap();
        let mut app = App::new();
        let stop = app.prefs.key(Binding::Stop);
        let change = FileJob::OpenMacro(stop).apply(&path).unwrap();
        app.finish_file(Ok(Some(change)));
        assert!(app.dirty);
        assert_eq!(app.tape.events.len(), 2);
        let original = app.tape.clone();
        std::fs::write(&path, "Unknown command").unwrap();
        let result = FileJob::OpenMacro(stop).apply(&path);
        app.finish_file(result.map(Some).map_err(|e| e.to_string()));
        assert!(app.dirty && app.error && Arc::ptr_eq(&original, &app.tape));
        let target = dir.path().join("sample.taskcraft");
        let saved = FileJob::SaveMacro(original, app.name.clone())
            .apply(&target)
            .unwrap();
        app.finish_file(Ok(Some(saved)));
        assert!(!app.dirty && !app.error);
        assert_eq!(app.name, "sample.taskcraft");
        assert_eq!(Tape::open(&target, stop).unwrap().events, app.tape.events);
    }

    #[test]
    fn saving_pads_keeps_unsaved_macro_changes() {
        let mut app = App::new();
        app.dirty = true;
        app.pads.dirty = true;
        app.pads.visible = true;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("set.taskpads");
        let saved = FileJob::SavePads(Vec::new()).apply(&path).unwrap();
        app.finish_file(Ok(Some(saved)));
        assert!(!app.pads.dirty && app.dirty);
        let loaded = FileJob::OpenPads.apply(&path).unwrap();
        app.finish_file(Ok(Some(loaded)));
        assert!(app.pads.bindings.is_empty() && app.dirty);
    }
}
