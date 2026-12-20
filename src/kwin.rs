// Made by Nordan
use crate::{Result, tape::Action};
use dbus::{MessageType, blocking::Connection};
use std::{io::Write, time::Duration};

const KWIN: &str = "org.kde.KWin";
const SCRIPTING: &str = "org.kde.kwin.Scripting";
const TIMEOUT: Duration = Duration::from_secs(2);

// Only one call can be in flight. KWin stops sending if TaskCraft exits.
const SCRIPT: &str = r#"
// Made by Nordan
let busy = false;
let changed = false;
function report() {
    if (busy) {
        changed = true;
        return;
    }
    busy = true;
    changed = false;
    const p = workspace.cursorPos;
    const g = workspace.virtualScreenGeometry;
    const point = JSON.stringify([p.x - g.x, p.y - g.y, g.width, g.height]);
    callDBus("DESTINATION", "/Cursor", "dev.nordan.TaskCraft", "Position", point, function() {
        busy = false;
        if (changed) report();
    });
}
workspace.cursorPosChanged.connect(report);
report();
"#;

pub struct Cursor {
    bus: Connection,
    owner: String,
    name: String,
    point: Action,
}

impl Cursor {
    pub fn start() -> Result<Option<Self>> {
        if !std::env::var("XDG_CURRENT_DESKTOP")
            .is_ok_and(|s| s.split(':').any(|v| v.eq_ignore_ascii_case("KDE")))
        {
            return Ok(None);
        }
        let bus = Connection::new_session()?;
        let (owner,): (String,) = bus
            .with_proxy("org.freedesktop.DBus", "/org/freedesktop/DBus", TIMEOUT)
            .method_call("org.freedesktop.DBus", "GetNameOwner", (KWIN,))?;
        let name = format!("taskcraft-{}", bus.unique_name());
        let mut file = tempfile::Builder::new().suffix(".js").tempfile()?;
        file.write_all(SCRIPT.replace("DESTINATION", &bus.unique_name()).as_bytes())?;
        let path = file.path().to_str().ok_or("Invalid temporary path.")?;
        let (id,): (i32,) = bus
            .with_proxy(owner.as_str(), "/Scripting", TIMEOUT)
            .method_call(SCRIPTING, "loadScript", (path, &name))?;
        if id < 0 {
            return Err("KWin could not load the cursor script.".into());
        }
        let mut cursor = Self {
            bus,
            owner,
            name,
            point: Action::Absolute(0, 0),
        };
        let script = format!("/Scripting/Script{id}");
        let () = cursor
            .bus
            .with_proxy(cursor.owner.as_str(), script, TIMEOUT)
            .method_call("org.kde.kwin.Script", "run", ())?;
        // Do not record the starting position as activity until a mouse event.
        cursor.point = cursor
            .read(TIMEOUT)?
            .ok_or("KWin did not report the cursor position.")?;
        Ok(Some(cursor))
    }

    fn read(&self, timeout: Duration) -> Result<Option<Action>> {
        let channel = self.bus.channel();
        let deadline = std::time::Instant::now() + timeout;
        for _ in 0..16 {
            let Some(msg) = channel.blocking_pop_message(
                deadline.saturating_duration_since(std::time::Instant::now()),
            )?
            else {
                break;
            };
            if msg.msg_type() != MessageType::MethodCall
                || msg.sender().as_deref() != Some(self.owner.as_str())
                || msg.path().as_deref() != Some("/Cursor")
                || msg.interface().as_deref() != Some("dev.nordan.TaskCraft")
                || msg.member().as_deref() != Some("Position")
            {
                continue;
            }
            channel
                .send(msg.method_return())
                .map_err(|_| "KWin disconnected.")?;
            let payload = msg.get1::<&str>().ok_or("Invalid cursor position.")?;
            return Ok(Some(position(serde_json::from_str(payload)?)?));
        }
        Ok(None)
    }

    pub fn poll(&mut self, out: &mut Vec<Action>) -> Result<()> {
        // Replace raw counts with the position after KWin applies acceleration.
        out.retain(|a| !matches!(a, Action::Relative(..) | Action::Absolute(..)));
        let click = out
            .iter()
            .position(|a| matches!(a, Action::Button(..) | Action::Scroll(..)));
        let latest = self.read(Duration::ZERO)?;
        if let Some(point) = latest {
            self.point = point;
        }
        if latest.is_some() || click.is_some() {
            out.insert(click.unwrap_or(out.len()), self.point);
        }
        Ok(())
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        let _: std::result::Result<(bool,), _> = self
            .bus
            .with_proxy(self.owner.as_str(), "/Scripting", TIMEOUT)
            .method_call(SCRIPTING, "unloadScript", (&self.name,));
    }
}

fn position([x, y, width, height]: [i32; 4]) -> Result<Action> {
    let axis = |value: i32, extent: i32| -> Result<u16> {
        if !(1..=65536).contains(&extent) {
            return Err("Invalid desktop size.".into());
        }
        let pixel = i64::from(value.clamp(0, extent - 1));
        // KWin rounds the logical position to the nearest pixel.
        let extent = i64::from(extent);
        Ok(((pixel * 65536 + extent / 2) / extent) as u16)
    };
    Ok(Action::Absolute(axis(x, width)?, axis(y, height)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_round_trips_at_scaled_desktop_sizes() {
        for width in [1366, 1920, 2560, 3840, 5120, 7680] {
            for x in 0..width {
                let Action::Absolute(dx, _) = position([x, 0, width, 1080]).unwrap() else {
                    unreachable!()
                };
                assert_eq!((i32::from(dx) * width + 32768) / 65536, x);
            }
        }
        assert!(position([0, 0, 0, 1080]).is_err());
    }
}
