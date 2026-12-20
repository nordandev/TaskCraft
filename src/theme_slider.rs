// Made by Nordan
use iced::time::Instant;

pub const WIDTH: u16 = 208;
const TRAVEL: f32 = WIDTH as f32 / 2.0;

pub struct Slider {
    pub position: f32,
    velocity: f32,
    frame: Option<Instant>,
    grab: Option<(f32, f32)>,
}

fn target(dark: bool) -> f32 {
    if dark { 0.0 } else { TRAVEL }
}

impl Slider {
    pub fn new(dark: bool) -> Self {
        Self {
            position: target(dark),
            velocity: 0.0,
            frame: None,
            grab: None,
        }
    }

    pub fn moving(&self) -> bool {
        self.frame.is_some()
    }

    pub fn fraction(&self) -> f32 {
        self.position / TRAVEL
    }

    pub fn drag(&mut self, x: u16) {
        let x = f32::from(x);
        let (start, origin) = *self.grab.get_or_insert((x, self.position));
        self.frame = None;
        self.velocity = 0.0;
        self.position = (origin + x - start).clamp(0.0, TRAVEL);
    }

    pub fn release(&mut self) -> Option<bool> {
        let (start, origin) = self.grab.take()?;
        Some(if (origin - self.position).abs() < 3.0 {
            start < TRAVEL
        } else {
            self.position < TRAVEL / 2.0
        })
    }

    pub fn settle(&mut self, dark: bool) {
        self.grab = None;
        if self.position == target(dark) || !motion_enabled() {
            *self = Self::new(dark);
        } else {
            self.frame = Some(Instant::now());
        }
    }

    pub fn step(&mut self, dark: bool, now: Instant) {
        let Some(last) = self.frame else { return };
        // A critically damped spring keeps its velocity when the target changes.
        let dt = now.saturating_duration_since(last).as_secs_f32();
        let delta = self.position - target(dark);
        let rate = 32.0;
        let decay = (-rate * dt).exp();
        let v = self.velocity + rate * delta;
        self.position = (target(dark) + (delta + v * dt) * decay).clamp(0.0, TRAVEL);
        self.velocity = (self.velocity - rate * v * dt) * decay;
        self.frame = Some(now);
        if (self.position - target(dark)).abs() < 0.1 {
            *self = Self::new(dark);
        }
    }
}

#[cfg(windows)]
fn motion_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = 0i32;
    // The system writes a BOOL into the supplied buffer.
    unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0) != 0
            && enabled != 0
    }
}

#[cfg(target_os = "linux")]
fn motion_enabled() -> bool {
    static ENABLED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .map_or(true, |r| {
                !r.status.success() || r.stdout.trim_ascii() != b"false"
            })
    });
    *ENABLED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_preserves_grab_offset_and_snaps_at_halfway() {
        let mut slider = Slider::new(true);
        slider.drag(20);
        slider.drag(71);
        assert_eq!(slider.position, 51.0);
        assert_eq!(slider.release(), Some(true));
        slider.drag(72);
        slider.drag(75);
        assert_eq!(slider.release(), Some(false));
        slider.drag(180);
        assert_eq!(slider.release(), Some(false));
    }

    #[test]
    fn spring_settles_without_overshoot_at_normal_and_slow_speed() {
        for step in [1600, 16667] {
            let start = Instant::now();
            let mut slider = Slider::new(true);
            slider.frame = Some(start);
            let mut now = start;
            for dark in [false, true] {
                slider.frame = Some(now);
                for _ in 0..200 {
                    let before = slider.position;
                    now += std::time::Duration::from_micros(step);
                    slider.step(dark, now);
                    assert!((0.0..=TRAVEL).contains(&slider.position));
                    assert!(
                        (slider.position - target(dark)).abs() <= (before - target(dark)).abs()
                    );
                }
                assert_eq!(slider.position, target(dark));
                assert!(!slider.moving());
            }
        }
    }
}
