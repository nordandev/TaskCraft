// Made by Nordan
use crate::{Result, Shortcut, engine::Progress, platform::Device, tape::Action};
use iced::keyboard::{Key, Modifiers, key::Named};
use serde::{Deserialize, Serialize};
use std::{
    sync::atomic::Ordering::Relaxed,
    thread,
    time::{Duration, Instant},
};

pub const LIMITS: [u32; 12] = [0, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 5000];
pub const MAX_RATE: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub trigger: Shortcut,
    pub target: Shortcut,
    pub rate: u8,
    pub double: bool,
    pub limit: u32,
    pub delay: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            trigger: Shortcut { vk: 117, mods: 0 },
            target: Shortcut { vk: 1, mods: 0 },
            rate: 10,
            double: false,
            limit: 0,
            delay: 1,
        }
    }
}

pub fn keyboard_target(key: &Key) -> Option<Shortcut> {
    let vk = match key.as_ref() {
        Key::Named(Named::Space) => 32,
        Key::Named(Named::Enter) => 13,
        Key::Named(Named::ArrowLeft) => 37,
        Key::Named(Named::ArrowUp) => 38,
        Key::Named(Named::ArrowRight) => 39,
        Key::Named(Named::ArrowDown) => 40,
        _ => Shortcut::from_key(key, Modifiers::empty())?.vk,
    };
    Some(Shortcut { vk, mods: 0 })
}

impl Options {
    pub fn validate(self, stop: Shortcut) -> Result<()> {
        let key = self.target;
        if key.mods != 0
            || !(key.mouse_button().is_some()
                || matches!(key.vk, 13 | 32 | 37..=40 | 112..=123)
                || key.vk.is_ascii_uppercase()
                || key.vk.is_ascii_digit())
        {
            return Err("Choose a mouse button or a single key.".into());
        }
        if key.vk == stop.vk || key.vk == self.trigger.vk {
            return Err("Choose a different input from Start or Stop.".into());
        }
        if !(1..=MAX_RATE).contains(&self.rate)
            || !LIMITS.contains(&self.limit)
            || !matches!(self.delay, 0 | 1 | 3 | 5)
        {
            return Err("Invalid auto clicker settings.".into());
        }
        Ok(())
    }

    fn press(self) -> Result<Action> {
        if let Some(button) = self.target.mouse_button() {
            return Ok(Action::Button(button, true));
        }
        let vk = self.target.vk;
        #[cfg(windows)]
        return Ok(Action::Key(vk, matches!(vk, 37..=40), true));
        #[cfg(target_os = "linux")]
        {
            let code = crate::import::evdev(vk).ok_or("Unsupported keyboard key.")?;
            let offset = if crate::platform::is_wayland() { 0 } else { 8 };
            Ok(Action::Key(code + offset, false, true))
        }
    }
}

pub fn run(options: Options, state: &Progress, stop: Shortcut, device: &mut Device) -> Result<u32> {
    options.validate(stop)?;
    let down = options.press()?;
    let (up, _) = down.release().ok_or("Invalid clicker input.")?;
    let mut pending = Vec::new();
    let interval = Duration::from_secs(1) / u32::from(options.rate);
    let pair_gap = (interval / 2).min(Duration::from_millis(60));
    let mut due = Instant::now() + Duration::from_secs(options.delay.into());
    let mut second = false;
    let mut count = 0u32;
    loop {
        if state.stop.load(Relaxed) || device.poll(&mut pending)? {
            break;
        }
        let next = if second { due + pair_gap } else { due };
        let remaining = next.saturating_duration_since(Instant::now());
        if !remaining.is_zero() {
            thread::sleep(remaining.min(Duration::from_millis(8)));
            continue;
        }
        state.ready.store(true, Relaxed);
        device.send(down)?;
        thread::sleep((pair_gap / 2).min(Duration::from_millis(12)));
        // Always release the input before checking for cancellation.
        if let Err(error) = device.send(up) {
            let _ = device.send(up);
            return Err(error);
        }
        if options.double && !second {
            second = true;
            continue;
        }
        second = false;
        count = count.saturating_add(1);
        state.count.store(count, Relaxed);
        if options.limit == count {
            break;
        }
        due += interval;
        if due < Instant::now() {
            due = Instant::now() + interval;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Binding, Preferences};

    #[test]
    fn clicker_validates_rate_and_repeat_limits() {
        let stop = Preferences::default().key(Binding::Stop);
        for rate in [0, 1, 50, 100, 101] {
            for limit in [0, 1, 100, 5000, 5001] {
                let options = Options {
                    rate,
                    limit,
                    ..Default::default()
                };
                assert_eq!(
                    options.validate(stop).is_ok(),
                    (1..=100).contains(&rate) && limit <= 5000
                );
            }
        }
    }

    #[test]
    fn repeated_mouse_buttons_and_keys_have_matching_releases() {
        use iced::mouse::Button::*;
        for (button, number) in [(Left, 1), (Middle, 2), (Right, 3), (Back, 4), (Forward, 5)] {
            let target = Shortcut::from_mouse(button).unwrap();
            let press = Options {
                target,
                ..Default::default()
            }
            .press()
            .unwrap();
            assert_eq!(press, Action::Button(number, true));
            assert_eq!(press.release(), Some((Action::Button(number, false), true)));
        }
        let target = keyboard_target(&Key::Named(Named::Space)).unwrap();
        let press = Options {
            target,
            ..Default::default()
        }
        .press()
        .unwrap();
        let Action::Key(code, extended, true) = press else {
            panic!()
        };
        assert_eq!(
            press.release(),
            Some((Action::Key(code, extended, false), true))
        );
    }
}
