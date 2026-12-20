// Made by Nordan
#[path = "wayland.rs"]
mod wayland;
#[path = "x11.rs"]
mod x11;

use crate::{Result, Shortcut, tape::Action};
use iced::futures::channel::oneshot::Sender;

pub fn is_wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
        || [
            "WAYLAND_DISPLAY",
            "WAYLAND_SOCKET",
            "HYPRLAND_INSTANCE_SIGNATURE",
        ]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|s| !s.is_empty()))
}

pub enum GlobalKey {
    Wayland { _key: wayland::GlobalKey },
    X11 { _key: x11::GlobalKey },
}

impl GlobalKey {
    pub fn register(pressed: Sender<()>, shortcut: Shortcut) -> Result<Self> {
        if is_wayland() {
            Ok(Self::Wayland {
                _key: wayland::GlobalKey::register(pressed, shortcut)?,
            })
        } else {
            Ok(Self::X11 {
                _key: x11::GlobalKey::register(pressed, shortcut)?,
            })
        }
    }
}

#[derive(Clone)]
pub struct PadOutput(Option<wayland::SharedOutput>);
impl PadOutput {
    pub fn prepare(absolute: bool) -> Result<Self> {
        Ok(Self(
            is_wayland()
                .then(|| wayland::Output::shared(absolute))
                .transpose()?,
        ))
    }
}

pub enum Device {
    Wayland(Box<wayland::Device>),
    X11(Box<x11::Device>),
}

impl Device {
    pub fn open(
        recording: bool,
        pads: Option<&PadOutput>,
        absolute: bool,
        stop: Shortcut,
    ) -> Result<Self> {
        if is_wayland() {
            Ok(Self::Wayland(Box::new(wayland::Device::open(
                recording,
                pads.and_then(|p| p.0.clone()),
                absolute,
                stop,
            )?)))
        } else {
            Ok(Self::X11(Box::new(x11::Device::open(stop)?)))
        }
    }

    pub fn stop_code(&self) -> u8 {
        match self {
            Self::Wayland(device) => device.stop_code(),
            Self::X11(device) => device.stop_code(),
        }
    }

    pub fn record(&mut self, source: crate::settings::InputSource) -> Result<[bool; 256]> {
        match self {
            Self::Wayland(device) => device.record(source),
            Self::X11(device) => device.record(source),
        }
    }

    pub fn poll(&mut self, out: &mut Vec<Action>) -> Result<bool> {
        match self {
            Self::Wayland(device) => device.poll(out),
            Self::X11(device) => device.poll(out),
        }
    }

    pub fn send(&mut self, action: Action) -> Result<()> {
        match self {
            Self::Wayland(device) => device.send(action),
            Self::X11(device) => device.send(action),
        }
    }
}
