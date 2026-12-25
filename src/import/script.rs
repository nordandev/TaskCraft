// Made by Nordan
use super::{
    Action, Builder, Format, Result,
    keys::{named, printable},
};
use std::borrow::Cow;

fn decode(data: &[u8]) -> Result<Cow<'_, str>> {
    if let Some(raw) = data.strip_prefix(&[255, 254]) {
        if raw.len() % 2 != 0 {
            return Err("Incomplete UTF-16 text.".into());
        }
        let units = raw
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes);
        return Ok(char::decode_utf16(units).collect::<std::result::Result<String, _>>()?.into());
    }
    Ok(std::str::from_utf8(data.strip_prefix(&[239, 187, 191]).unwrap_or(data))?.into())
}

fn arguments(args: &str) -> Result<&str> {
    let value = if let Some(inner) = args.strip_prefix('"') {
        inner.strip_suffix('"').ok_or("Missing closing quote.")?
    } else {
        args
    };
    if value.contains(['"', '\x60', '%']) {
        return Err("Only literal arguments are supported.".into());
    }
    Ok(value)
}

fn starts_with_ignore_ascii_case(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
}

fn fields<'a, 'b>(
    parts: impl Iterator<Item = &'a str>,
    buffer: &'b mut [&'a str],
) -> Option<&'b [&'a str]> {
    let mut len = 0;
    for part in parts {
        *buffer.get_mut(len)? = part;
        len += 1;
    }
    Some(&buffer[..len])
}

impl Builder {
    pub(super) fn script(&mut self, format: Format, data: &[u8]) -> Result<()> {
        let source = decode(data)?;
        let mut ended = false;
        let mut hotkey = false;
        let mut block = false;
        let mut v2 = false;
        for (i, line) in source.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if line.len() > 65536 {
                return Err(format!("Line {} is too long.", i + 1).into());
            }
            let mut line = line;
            if matches!(format, Format::AutoHotkey) && !ended {
                if starts_with_ignore_ascii_case(line, "#requires autohotkey v2") {
                    v2 = true;
                }
                if !hotkey
                    && self.tape.events.is_empty()
                    && let Some((key, body)) = line.split_once("::")
                    && named(key.trim_start_matches(['^', '+', '!', '#'])).is_ok()
                {
                    hotkey = true;
                    line = body.trim();
                    if line.is_empty() {
                        continue;
                    }
                }
                if hotkey && !block && line == "{" && self.tape.events.is_empty() {
                    block = true;
                    v2 = true;
                    continue;
                }
                if block && line == "}" {
                    ended = true;
                    block = false;
                    continue;
                }
            }
            let result = if ended {
                Err("Unexpected command after Return.".into())
            } else if matches!(format, Format::Jitbit) {
                self.jitbit(line)
            } else if line.eq_ignore_ascii_case("return") {
                ended = true;
                Ok(())
            } else {
                self.ahk(line, v2)
            };
            result.map_err(|e| format!("Line {}: {e}", i + 1))?;
        }
        if block {
            return Err("Missing closing brace.".into());
        }
        Ok(())
    }

    fn ahk(&mut self, line: &str, v2: bool) -> Result<()> {
        let (cmd, args) = line.split_once([',', ' ', '\t']).unwrap_or((line, ""));
        let args = args.trim();
        let args = if !args.starts_with('"')
            && let Some((head, _)) = args.split_once(" ;")
        {
            head.trim_end()
        } else {
            args
        };
        if cmd.eq_ignore_ascii_case("coordmode") {
            return match args.to_ascii_lowercase().replace(' ', "").as_str() {
                "mouse,screen" | r#""mouse","screen""# => Ok(()),
                _ => Err("Only screen coordinates are supported.".into()),
            };
        }
        if v2 && starts_with_ignore_ascii_case(cmd, "send") && !args.starts_with('"') {
            return Err("Expected quoted text.".into());
        }
        let args = arguments(args)?;
        if cmd.eq_ignore_ascii_case("sleep") {
            return self.delay(args.parse()?);
        }
        if ["send", "sendinput", "sendevent"]
            .iter()
            .any(|s| cmd.eq_ignore_ascii_case(s))
        {
            return self.send(args);
        }
        if cmd.eq_ignore_ascii_case("sendtext") || cmd.eq_ignore_ascii_case("sendraw") {
            return self.literal(args);
        }
        if cmd.eq_ignore_ascii_case("#requires")
            && starts_with_ignore_ascii_case(args, "autohotkey v")
        {
            return Ok(());
        }
        let moving = cmd.eq_ignore_ascii_case("mousemove");
        if !moving && !cmd.eq_ignore_ascii_case("click") {
            return Err("Unsupported AutoHotkey command.".into());
        }
        let parts = args.split([',', ' ', '\t']).filter(|s| !s.is_empty());
        let mut buffer = [""; 4];
        match fields(parts, &mut buffer) {
            Some([x, y] | [x, y, "0"]) if moving => self.position(x.parse()?, y.parse()?),
            _ if moving => Err("Expected MouseMove X, Y.".into()),
            Some([x, y, rest @ ..])
                if let (Ok(x), Ok(y)) = (x.parse::<i32>(), y.parse::<i32>()) =>
            {
                self.position(x, y)?;
                self.click(rest)
            }
            Some(options) => self.click(options),
            None => Err("Invalid click options.".into()),
        }
    }

    fn click(&mut self, fields: &[&str]) -> Result<()> {
        if fields.len() > 2 {
            return Err("Invalid click options.".into());
        }
        let mut button = 1;
        let mut count = 1;
        for field in fields {
            match field.to_ascii_lowercase().as_str() {
                "left" | "l" => button = 1,
                "middle" | "m" => button = 2,
                "right" | "r" => button = 3,
                n => count = n.parse::<u32>()?,
            }
        }
        self.repeat_pair(count, |down| Action::Button(button, down))
    }

    fn literal(&mut self, value: &str) -> Result<()> {
        for c in value.chars() {
            let (key, shift) = printable(c)?;
            if shift {
                self.key(160, true)?;
            }
            self.keypress(key, 1)?;
            if shift {
                self.key(160, false)?;
            }
        }
        Ok(())
    }

    fn send(&mut self, value: &str) -> Result<()> {
        let mut chars = value.chars();
        let mut modifiers = Vec::new();
        while let Some(c) = chars.next() {
            let modifier = match c {
                '^' => 162,
                '+' => 160,
                '!' => 164,
                '#' => 91,
                _ => 0,
            };
            if modifier != 0 {
                if modifiers.contains(&modifier) {
                    return Err("Duplicate modifier.".into());
                }
                self.key(modifier, true)?;
                modifiers.push(modifier);
                continue;
            }
            if c == '{' {
                let (body, rest) = chars
                    .as_str()
                    .split_once('}')
                    .ok_or("Missing closing brace.")?;
                chars = rest.chars();
                let mut parts = body.split_ascii_whitespace();
                let name = parts.next().ok_or("Missing key.")?;
                let mode = parts.next().unwrap_or("1");
                if parts.next().is_some() {
                    return Err("Invalid key options.".into());
                }
                if name.len() == 1 && !name.as_bytes()[0].is_ascii_alphanumeric() {
                    if mode != "1" {
                        return Err("Invalid literal key.".into());
                    }
                    self.send_char(char::from(name.as_bytes()[0]), &mut modifiers)?;
                } else {
                    let key = named(name)?;
                    let down = mode.eq_ignore_ascii_case("down");
                    if down || mode.eq_ignore_ascii_case("up") {
                        self.key(key, down)?;
                    } else {
                        self.keypress(key, mode.parse()?)?;
                    }
                }
            } else if c == '}' {
                return Err("Unexpected closing brace.".into());
            } else {
                self.send_char(c, &mut modifiers)?;
            }
            for key in modifiers.drain(..).rev() {
                self.key(key, false)?;
            }
        }
        if !modifiers.is_empty() {
            return Err("Missing key after modifier.".into());
        }
        Ok(())
    }

    fn send_char(&mut self, c: char, modifiers: &mut Vec<u8>) -> Result<()> {
        let (key, shift) = printable(c)?;
        if shift && !modifiers.contains(&160) {
            self.key(160, true)?;
            modifiers.push(160);
        }
        self.keypress(key, 1)
    }

    fn jitbit(&mut self, line: &str) -> Result<()> {
        let (cmd, body) = line.split_once(" : ").ok_or("Invalid Jitbit macro.")?;
        if cmd.eq_ignore_ascii_case("type text") && !body.contains("{#") {
            return self.literal(body);
        }
        let mut buffer = [""; 6];
        match fields(body.split(" : "), &mut buffer) {
            Some([ms]) if cmd.eq_ignore_ascii_case("delay") => self.delay(ms.parse()?),
            Some([name, mode]) if cmd.eq_ignore_ascii_case("keyboard") => {
                let key = named(name)?;
                if mode.eq_ignore_ascii_case("keydown") {
                    self.key(key, true)
                } else if mode.eq_ignore_ascii_case("keyup") {
                    self.key(key, false)
                } else if mode.eq_ignore_ascii_case("keypress") {
                    self.keypress(key, 1)
                } else {
                    Err("Unsupported Jitbit key action.".into())
                }
            }
            Some([x, y, event, "0", current, "0"]) if cmd.eq_ignore_ascii_case("mouse") => {
                match *current {
                    "0" => self.position(x.parse()?, y.parse()?)?,
                    "1" => (),
                    _ => return Err("Unsupported mouse coordinates.".into()),
                }
                match event.to_ascii_lowercase().as_str() {
                    "move" => Ok(()),
                    "click" => self.click(&[]),
                    "rightclick" => self.click(&["right"]),
                    "doubleclick" => self.click(&["2"]),
                    "leftbuttondown" => self.emit(Action::Button(1, true)),
                    "leftbuttonup" => self.emit(Action::Button(1, false)),
                    "rightbuttondown" => self.emit(Action::Button(3, true)),
                    "rightbuttonup" => self.emit(Action::Button(3, false)),
                    _ => Err("Unsupported Jitbit mouse action.".into()),
                }
            }
            _ => Err("Unsupported Jitbit command.".into()),
        }
    }
}
