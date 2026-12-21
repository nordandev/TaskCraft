// Made by Nordan
use crate::{Control, Result, tape};
use iced::keyboard::{Key, Modifiers, key::Named};
use serde::{Deserialize, Serialize};
use std::{env, fmt, fs, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Record,
    Play,
    Stop,
    Open,
    Save,
    Back,
    Clicker,
}

impl Binding {
    pub const ALL: [Self; 7] = [
        Self::Record,
        Self::Play,
        Self::Stop,
        Self::Open,
        Self::Save,
        Self::Back,
        Self::Clicker,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Record => "Record",
            Self::Play => "Play",
            Self::Stop => "Stop",
            Self::Open => "Open",
            Self::Save => "Save",
            Self::Back => "Back",
            Self::Clicker => "Auto clicker",
        }
    }

    pub fn action(self) -> Control {
        match self {
            Self::Record => Control::Record,
            Self::Play => Control::Play,
            Self::Stop => Control::Stop,
            Self::Open => Control::Open,
            Self::Save => Control::Save,
            Self::Back => Control::Midi,
            Self::Clicker => Control::Click,
        }
    }
}

pub const ALT: u8 = 1;
pub const CTRL: u8 = 2;
pub const SHIFT: u8 = 4;
const FN: [Named; 12] = [
    Named::F1,
    Named::F2,
    Named::F3,
    Named::F4,
    Named::F5,
    Named::F6,
    Named::F7,
    Named::F8,
    Named::F9,
    Named::F10,
    Named::F11,
    Named::F12,
];

// Store virtual key numbers so the same shortcut can be translated by each backend.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shortcut {
    pub vk: u8,
    pub mods: u8,
}

impl Shortcut {
    pub fn from_mouse(button: iced::mouse::Button) -> Option<Self> {
        use iced::mouse::Button::*;
        let vk = match button {
            Left => 1,
            Right => 2,
            Middle => 4,
            Back => 5,
            Forward => 6,
            Other(_) => return None,
        };
        Some(Self { vk, mods: 0 })
    }

    pub fn mouse_button(self) -> Option<u8> {
        match self.vk {
            1 => Some(1),
            2 => Some(3),
            4 => Some(2),
            5 | 6 => Some(self.vk - 1),
            _ => None,
        }
    }

    pub fn from_key(key: &Key, modifiers: Modifiers) -> Option<Self> {
        if modifiers.logo() {
            return None;
        }
        let vk = match key.as_ref() {
            Key::Named(Named::Escape) => 27,
            Key::Named(name) => 112 + FN.iter().position(|k| *k == name)? as u8,
            Key::Character(s) if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() => {
                s.as_bytes()[0].to_ascii_uppercase()
            }
            _ => return None,
        };
        let mods = (u8::from(modifiers.alt()) * ALT)
            | (u8::from(modifiers.control()) * CTRL)
            | (u8::from(modifiers.shift()) * SHIFT);
        Some(Self { vk, mods })
    }
    fn check(self, binding: Binding) -> Result<()> {
        if binding == Binding::Clicker && self.mods == 0 && matches!(self.vk, 4..=6) {
            return Ok(());
        }
        let function = (112..=123).contains(&self.vk);
        if self.mods > 7 || self.mods.count_ones() > 2 {
            return Err("Use up to two modifiers.".into());
        }
        if self.vk == 27 && self.mods == 0 && binding == Binding::Back {
            return Ok(());
        }
        if !(function || self.vk.is_ascii_uppercase() || self.vk.is_ascii_digit()) {
            return Err("Use a function key, letter or number.".into());
        }
        if !function
            && self.mods & (CTRL | ALT) == 0
            && matches!(binding, Binding::Record | Binding::Play | Binding::Stop | Binding::Clicker)
        {
            return Err("Use a function key or add Ctrl or Alt.".into());
        }
        if (self.vk == 115 && self.mods & ALT != 0) || (function && self.mods == (CTRL | ALT)) {
            return Err("Choose a shortcut that the system does not use.".into());
        }
        if cfg!(windows)
            && self.vk == 123
            && matches!(binding, Binding::Record | Binding::Play | Binding::Stop | Binding::Clicker)
        {
            return Err("Windows reserves F12 for debugging.".into());
        }
        Ok(())
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, name) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
            if self.mods & flag != 0 {
                f.write_str(name)?;
            }
        }
        match self.vk {
            1 => f.write_str("Left click"),
            2 => f.write_str("Right click"),
            4 => f.write_str("Middle click"),
            5 => f.write_str("Mouse 4"),
            6 => f.write_str("Mouse 5"),
            13 => f.write_str("Enter"),
            27 => f.write_str("Esc"),
            32 => f.write_str("Space"),
            37 => f.write_str("Left"),
            38 => f.write_str("Up"),
            39 => f.write_str("Right"),
            40 => f.write_str("Down"),
            112..=123 => write!(f, "F{}", self.vk - 111),
            key => write!(f, "{}", char::from(key)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputSource {
    #[default]
    Both,
    Keyboard,
    Mouse,
}

impl InputSource {
    pub fn accepts(self, action: tape::Action) -> bool {
        match action {
            tape::Action::Key(..) => self.keyboard(),
            _ => self.mouse(),
        }
    }

    pub fn keyboard(self) -> bool {
        self != Self::Mouse
    }

    pub fn mouse(self) -> bool {
        self != Self::Keyboard
    }

    pub fn next(self) -> Self {
        match self {
            Self::Both => Self::Keyboard,
            Self::Keyboard => Self::Mouse,
            Self::Mouse => Self::Both,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    pub dark: bool,
    #[serde(default)]
    pub source: InputSource,
    #[serde(default = "enabled_by_default")]
    pub auto_trim: bool,
    #[serde(default)]
    pub sounds: bool,
    #[serde(default)]
    pub record_delay: bool,
    // Older settings files include this field.
    #[serde(default, skip_serializing)]
    play_delay: bool,
    #[serde(default = "enabled_by_default")]
    pub check_updates: bool,
    #[serde(default)]
    pub clicker: crate::clicker::Options,
    keys: [Shortcut; 6],
}

fn enabled_by_default() -> bool {
    true
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            dark: true,
            source: InputSource::Both,
            auto_trim: true,
            clicker: Default::default(),
            sounds: false,
            record_delay: false,
            play_delay: false,
            check_updates: enabled_by_default(),
            keys: [
                (119, 0),
                (120, 0),
                (121, 0),
                (b'O', CTRL),
                (b'S', CTRL),
                (27, 0),
            ]
            .map(|(vk, mods)| Shortcut { vk, mods }),
        }
    }
}

impl Preferences {
    pub fn key(self, binding: Binding) -> Shortcut {
        match binding {
            Binding::Clicker => self.clicker.trigger,
            _ => self.keys[binding as usize],
        }
    }
    pub fn find(self, key: Shortcut) -> Option<Binding> {
        Binding::ALL.into_iter().find(|&b| self.key(b) == key)
    }
    pub fn assign(&mut self, binding: Binding, key: Shortcut) -> Result<()> {
        key.check(binding)?;
        if let Some(other) = self.find(key)
            && other != binding
        {
            return Err(format!("{key} is assigned to {}.", other.label()).into());
        }
        if matches!(binding, Binding::Stop | Binding::Clicker) && key.vk == self.clicker.target.vk {
            return Err("Choose a different key from the repeated input.".into());
        }
        if binding == Binding::Clicker {
            self.clicker.trigger = key;
        } else {
            self.keys[binding as usize] = key;
        }
        Ok(())
    }
    pub fn load() -> Result<Self> {
        let path = path()?;
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut prefs: Self = tape::load_json(&path, 4096)?;
        prefs.validate()?;
        Ok(prefs)
    }
    fn validate(&mut self) -> Result<()> {
        self.play_delay = false;
        let defaults = Self::default();
        let fixed = [Binding::Open, Binding::Save, Binding::Back];
        for binding in fixed {
            self.keys[binding as usize] = defaults.key(binding);
        }
        // Older versions allowed plain Record keys and reassignment of Ctrl+O and Ctrl+S.
        for binding in [Binding::Record, Binding::Play, Binding::Stop] {
            let key = self.key(binding);
            if key.check(binding).is_ok() && !fixed.iter().any(|&b| self.key(b) == key) {
                continue;
            }
            self.keys[binding as usize] = (119..=123)
                .chain(112..119)
                .map(|vk| Shortcut { vk, mods: 0 })
                .find(|&k| k.check(binding).is_ok() && self.find(k).is_none())
                .ok_or("No available shortcut.")?;
        }
        // Existing shortcuts take precedence over the new clicker shortcut.
        if self.keys.contains(&self.clicker.trigger)
            || self.clicker.trigger.check(Binding::Clicker).is_err()
        {
            self.clicker.trigger = (112..=122)
                .map(|vk| Shortcut { vk, mods: 0 })
                .find(|k| !self.keys.contains(k) && k.vk != self.clicker.target.vk)
                .ok_or("No available clicker shortcut.")?;
        }
        self.clicker.validate(self.key(Binding::Stop))?;
        for binding in Binding::ALL {
            self.assign(binding, self.key(binding))?;
        }
        Ok(())
    }
    pub fn save(&self) -> Result<()> {
        if *self == Self::default() {
            return clear();
        }
        let path = path()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        tape::save_json(&path, self)
    }
}

pub const FILE_NAME: &str = "dev.nordan.TaskCraft.json";

fn path() -> Result<PathBuf> {
    #[cfg(windows)]
    let dir = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "linux")]
    let dir = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    Ok(dir
        .filter(|d| d.is_absolute())
        .ok_or("Missing settings directory.")?
        .join(FILE_NAME))
}

pub fn clear() -> Result<()> {
    match fs::remove_file(path()?) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result.map_err(Into::into),
    }
}

pub struct Editor {
    pub original: Preferences,
    pub capture: Option<Binding>,
    pub consent: bool,
    pub theme: crate::theme_slider::Slider,
    switches: [(Control, bool, crate::theme_slider::Slider); 4],
}

impl Preferences {
    fn switches(&self) -> [(Control, bool); 4] {
        [
            (Control::AutoTrim, self.auto_trim),
            (Control::RecordDelay, self.record_delay),
            (Control::Updates, self.check_updates),
            (Control::Sounds, self.sounds),
        ]
    }
}

impl Editor {
    pub fn new(prefs: Preferences) -> Self {
        use crate::theme_slider::Slider;
        Self {
            original: prefs,
            capture: None,
            consent: false,
            theme: Slider::new(prefs.dark),
            switches: prefs.switches().map(|(id, on)| (id, on, Slider::new(!on))),
        }
    }

    pub fn switch_position(&self, control: Control) -> f32 {
        self.switches.iter().find(|s| s.0 == control).unwrap().2.fraction()
    }

    pub fn sync_switches(&mut self, prefs: Preferences) {
        for ((_, on, slider), (_, next)) in self.switches.iter_mut().zip(prefs.switches()) {
            if *on != next {
                *on = next;
                slider.settle(!next);
            }
        }
    }

    pub fn moving(&self) -> bool {
        self.theme.moving() || self.switches.iter().any(|(_, _, slider)| slider.moving())
    }

    pub fn step(&mut self, dark: bool, now: iced::time::Instant) {
        self.theme.step(dark, now);
        for (_, on, slider) in &mut self.switches {
            slider.step(!*on, now);
        }
    }
}

pub fn modifier(code: u8) -> u8 {
    #[cfg(windows)]
    match code {
        16 | 160 | 161 => SHIFT,
        17 | 162 | 163 => CTRL,
        18 | 164 | 165 => ALT,
        _ => 0,
    }
    #[cfg(target_os = "linux")]
    {
        static WAYLAND: std::sync::LazyLock<bool> =
            std::sync::LazyLock::new(crate::platform::is_wayland);
        let raw = if *WAYLAND {
            code
        } else {
            code.saturating_sub(8)
        };
        raw_modifier(raw)
    }
}

#[cfg(target_os = "linux")]
fn raw_modifier(code: u8) -> u8 {
    match code {
        42 | 54 => SHIFT,
        29 | 97 => CTRL,
        56 | 100 => ALT,
        _ => 0,
    }
}

#[derive(Default)]
pub struct ModifiersDown(Vec<(u8, u8)>);

impl ModifiersDown {
    pub fn update(&mut self, code: u8, down: bool) {
        let flag = modifier(code);
        if flag != 0 {
            self.0.retain(|(c, _)| *c != code);
            if down {
                self.0.push((code, flag));
            }
        }
    }
    pub fn mask(&self) -> u8 {
        self.0.iter().fold(0, |mask, (_, flag)| mask | flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_keeps_explicit_trim_and_existing_f6_binding() {
        let mut saved = serde_json::to_value(Preferences::default()).unwrap();
        saved.as_object_mut().unwrap().remove("clicker");
        saved["auto_trim"] = false.into();
        saved["play_delay"] = true.into();
        saved["keys"][0]["vk"] = 117.into();
        saved["keys"][3]["vk"] = 65.into();
        let mut prefs: Preferences = serde_json::from_value(saved).unwrap();
        prefs.validate().unwrap();
        assert!(!prefs.auto_trim && !prefs.play_delay);
        assert_eq!(prefs.key(Binding::Record).vk, 117);
        assert_ne!(prefs.clicker.trigger, prefs.key(Binding::Record));
        assert_eq!(prefs.key(Binding::Open), Preferences::default().key(Binding::Open));
        assert!(serde_json::to_value(prefs).unwrap().get("play_delay").is_none());
    }

    #[test]
    fn clicker_shortcuts_cannot_replay_themselves_or_take_stop() {
        use iced::mouse::Button;
        let mut prefs = Preferences::default();
        let stop = prefs.key(Binding::Stop);
        assert!(prefs.assign(Binding::Clicker, stop).is_err());
        for button in [Button::Left, Button::Right] {
            let key = Shortcut::from_mouse(button).unwrap();
            assert!(prefs.assign(Binding::Clicker, key).is_err());
        }
        for button in [Button::Middle, Button::Back, Button::Forward] {
            let key = Shortcut::from_mouse(button).unwrap();
            prefs.assign(Binding::Clicker, key).unwrap();
            assert_eq!(prefs.find(key), Some(Binding::Clicker));
            prefs.clicker.target = key;
            assert!(prefs.clicker.validate(stop).is_err());
            prefs.clicker.target = stop;
            assert!(prefs.clicker.validate(stop).is_err());
        }
    }

    #[test]
    fn old_preferences_keep_the_theme_and_safe_shortcuts() {
        let mut prefs: Preferences = serde_json::from_str(
            r#"{
            "dark":false, "keys":[{"vk":65,"mods":0},{"vk":119,"mods":0},
            {"vk":121,"mods":0},{"vk":79,"mods":2},{"vk":83,"mods":2},{"vk":27,"mods":0}]
        }"#,
        )
        .unwrap();
        prefs.validate().unwrap();
        assert_eq!(prefs.source, InputSource::Both);
        assert!(prefs.auto_trim);
        assert!(!prefs.sounds);
        assert!(!prefs.dark && !prefs.record_delay && !prefs.play_delay && prefs.check_updates);
        assert_eq!(prefs.key(Binding::Play).vk, 119);
        assert_eq!(prefs.key(Binding::Record).vk, 120);
        assert!(
            prefs
                .assign(Binding::Record, Shortcut { vk: b'R', mods: 0 })
                .is_err()
        );
        let custom = Shortcut {
            vk: b'R',
            mods: CTRL,
        };
        prefs.assign(Binding::Record, custom).unwrap();
        prefs.record_delay = true;
        prefs.source = InputSource::Mouse;
        prefs.auto_trim = false;
        prefs.sounds = true;
        prefs.check_updates = false;
        let saved = serde_json::to_string(&prefs).unwrap();
        assert_eq!(serde_json::from_str::<Preferences>(&saved).unwrap(), prefs);
    }
}
