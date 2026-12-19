// Made by Nordan
use crate::{Result, tape::Action};

// Linux input-event-codes.h. TaskCraft numbers buttons left, middle, right, back, forward.
pub const BUTTONS: [u16; 5] = [0x110, 0x112, 0x111, 0x113, 0x114];
pub const STOP: u16 = 68;

#[derive(Default)]
pub struct Frame {
    x: i32,
    y: i32,
}

impl Frame {
    fn flush(&mut self, out: &mut Vec<Action>) {
        if self.x != 0 || self.y != 0 {
            out.push(Action::Relative(self.x as i16, self.y as i16));
            *self = Self::default();
        }
    }

    pub fn input(
        &mut self,
        kind: u16,
        code: u16,
        value: i32,
        out: &mut Vec<Action>,
    ) -> Result<bool> {
        match (kind, code) {
            (0, 0) => self.flush(out), // SYN_REPORT ends a pointer sample.
            (0, 3) => return Err("Input events were lost. Try recording again.".into()),
            (1, STOP) => return Ok(value == 1),
            (1, _) if matches!(value, 0 | 1) => {
                self.flush(out);
                if let Some(i) = BUTTONS.iter().position(|&b| b == code) {
                    out.push(Action::Button(i as u8 + 1, value == 1));
                } else if let 1..=255 = code {
                    out.push(Action::Key(code as u8, false, value == 1));
                }
            }
            (2, 0 | 1) => {
                let axis = if code == 0 { &mut self.x } else { &mut self.y };
                *axis = axis
                    .saturating_add(value)
                    .clamp(i16::MIN.into(), i16::MAX.into());
            }
            // Ignore the high-resolution copies of REL_HWHEEL and REL_WHEEL.
            (2, 6 | 8) if value != 0 => {
                self.flush(out);
                out.push(Action::Scroll(value.clamp(-10, 10) as i16 * 120, code == 6));
            }
            _ => (),
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_motion_per_report_and_no_duplicate_wheel() {
        let mut frame = Frame::default();
        let mut out = vec![];
        for (kind, code, value) in [
            (2, 0, 4),
            (2, 1, -3),
            (0, 0, 0),
            (2, 11, -120),
            (2, 8, -1),
            (2, 6, 2),
            (0, 0, 0),
        ] {
            assert!(!frame.input(kind, code, value, &mut out).unwrap());
        }
        assert_eq!(
            out,
            [
                Action::Relative(4, -3),
                Action::Scroll(-120, false),
                Action::Scroll(240, true)
            ]
        );
    }

    #[test]
    fn buttons_keys_and_stop() {
        let mut frame = Frame::default();
        let mut out = vec![];
        for (code, value) in [(0x111, 1), (0x111, 0), (30, 1), (30, 2), (30, 0), (68, 0)] {
            assert!(!frame.input(1, code, value, &mut out).unwrap());
        }
        assert!(frame.input(1, 68, 1, &mut out).unwrap());
        assert_eq!(
            out,
            [
                Action::Button(3, true),
                Action::Button(3, false),
                Action::Key(30, false, true),
                Action::Key(30, false, false)
            ]
        );
        assert!(frame.input(0, 3, 0, &mut out).is_err());
    }
}
