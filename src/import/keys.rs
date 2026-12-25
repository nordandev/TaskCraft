// Made by Nordan
use super::{Action, Builder, Result};

impl Builder {
    pub(super) fn key(&mut self, vk: u8, down: bool) -> Result<()> {
        let (code, extended) = self.key_code(vk)?;
        self.emit(Action::Key(code, extended, down))
    }

    pub(super) fn keypress(&mut self, vk: u8, count: u32) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        let (code, extended) = self.key_code(vk)?;
        self.repeat_pair(count, |down| Action::Key(code, extended, down))
    }

    fn key_code(&self, vk: u8) -> Result<(u8, bool)> {
        if vk == self.stop.vk && self.stop.mods == 0 {
            return Err(format!("{} is reserved for Stop.", self.stop).into());
        }
        #[cfg(windows)]
        {
            if !(8..=254).contains(&vk) {
                return Err("Invalid virtual key.".into());
            }
            let extended = matches!(vk,0x21..=0x28|0x2c..=0x2e|0x5b..=0x5d|0x6f|0x90|0xa3|0xa5);
            Ok((vk, extended))
        }
        #[cfg(target_os = "linux")]
        {
            let code = evdev(vk).ok_or("Unsupported keyboard key.")?;
            Ok((if self.wayland { code } else { code + 8 }, false))
        }
    }
}

#[cfg(any(target_os = "linux", test))]
pub(crate) fn evdev(vk: u8) -> Option<u8> {
    // Standard US physical keys. The Xorg evdev driver adds eight to each code.
    Some(match vk {
        b'A'..=b'Z' => [
            30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47,
            17, 45, 21, 44,
        ][(vk - b'A') as usize],
        b'0' => 11,
        b'1'..=b'9' => vk - b'1' + 2,
        8 => 14,
        9 => 15,
        13 => 28,
        16 | 160 => 42,
        17 | 162 => 29,
        18 | 164 => 56,
        19 => 119,
        20 => 58,
        27 => 1,
        32 => 57,
        33 => 104,
        34 => 109,
        35 => 107,
        36 => 102,
        37 => 105,
        38 => 103,
        39 => 106,
        40 => 108,
        44 => 99,
        45 => 110,
        46 => 111,
        91 => 125,
        92 => 126,
        93 => 127,
        96..=105 => [82, 79, 80, 81, 75, 76, 77, 71, 72, 73][(vk - 96) as usize],
        106 => 55,
        107 => 78,
        109 => 74,
        110 => 83,
        111 => 98,
        112..=121 => vk - 112 + 59,
        122 => 87,
        123 => 88,
        144 => 69,
        145 => 70,
        161 => 54,
        163 => 97,
        165 => 100,
        186 => 39,
        187 => 13,
        188 => 51,
        189 => 12,
        190 => 52,
        191 => 53,
        192 => 41,
        219 => 26,
        220 => 43,
        221 => 27,
        222 => 40,
        _ => return None,
    })
}

pub(super) fn printable(ch: char) -> Result<(u8, bool)> {
    if ch.is_ascii_alphanumeric() {
        return Ok((ch.to_ascii_uppercase() as u8, ch.is_ascii_uppercase()));
    }
    let plain = " 1234567890-=[]\\;',./\x60";
    let shifted = " !@#$%^&*()_+{}|:\"<>?~";
    let i = plain
        .find(ch)
        .or_else(|| shifted.find(ch))
        .ok_or("Expected a US keyboard character.")?;
    Ok((
        [
            32, 49, 50, 51, 52, 53, 54, 55, 56, 57, 48, 189, 187, 219, 221, 220, 186, 222, 188,
            190, 191, 192,
        ][i],
        !plain.contains(ch),
    ))
}

pub(super) fn named(name: &str) -> Result<u8> {
    if name.len() == 1 {
        return Ok(printable(name.as_bytes()[0] as char)?.0);
    }
    Ok(match name.to_ascii_lowercase().as_str() {
        "backspace" | "bs" => 8,
        "tab" => 9,
        "return" | "enter" => 13,
        "shift" | "lshift" | "shiftleft" => 160,
        "rshift" | "shiftright" => 161,
        "ctrl" | "control" | "lctrl" | "controlleft" => 162,
        "rctrl" | "controlright" => 163,
        "alt" | "lalt" | "altleft" => 164,
        "ralt" | "altright" => 165,
        "capslock" => 20,
        "esc" | "escape" => 27,
        "space" => 32,
        "pgup" | "pageup" => 33,
        "pgdn" | "pagedown" => 34,
        "end" => 35,
        "home" => 36,
        "left" => 37,
        "up" => 38,
        "right" => 39,
        "down" => 40,
        "ins" | "insert" => 45,
        "delete" | "del" => 46,
        "lwin" | "win" => 91,
        "rwin" => 92,
        f if f.starts_with('f') => {
            111 + f[1..]
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=12).contains(n))
                .ok_or("Invalid function key.")?
        }
        _ => return Err("Unsupported key name.".into()),
    })
}
