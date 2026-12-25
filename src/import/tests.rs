// Made by Nordan
use super::*;
use std::fs;

fn open(name: &str, data: &[u8]) -> Result<Tape> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(name);
    fs::write(&path, data)?;
    Tape::open(
        &path,
        crate::Preferences::default().key(crate::Binding::Stop),
    )
}

fn rec(rows: &[[u32; 4]]) -> Vec<u8> {
    rows.iter()
        .flat_map(|&[msg, l, h, ts]| [msg, l, h, ts, 0])
        .flat_map(u32::to_le_bytes)
        .collect()
}

#[test]
fn tiny_task_wraps_clock_and_preserves_input() {
    let bytes = rec(&[[0x100, 0x1e41, 0, u32::MAX - 9], [0x101, 0x1e41, 0, 10]]);
    let tape = open("macro.REC", &bytes).unwrap();
    assert_eq!(tape.duration_ms, 20);
    assert_eq!(
        tape.events,
        open(
            "key.mcr",
            b"Keyboard : A : KeyDown\nDELAY : 20\nKeyboard : A : KeyUp"
        )
        .unwrap()
        .events
    );
    assert!(open("bad.rec", &bytes[..39]).is_err());
    assert!(open("bad.rec", &rec(&[[0x2000, 0, 0, 0]])).is_err());
    assert!(open("bad.rec", &rec(&[[0x100, 65, 0, 15], [0x101, 65, 0, 14]])).is_err());
}

#[test]
fn screen_positions_and_buttons_match_across_formats() {
    let bytes = rec(&[
        [0x200, 12, 34, 900],
        [0x204, 12, 34, 900],
        [0x205, 12, 34, 900],
    ]);
    let inputs = [
        ("click.rec", &bytes[..]),
        (
            "click.ahk",
            b"CoordMode \"Mouse\", \"Screen\"\nClick 12, 34, Right",
        ),
        ("click.mcr", b"Mouse : 12 : 34 : RightClick : 0 : 0 : 0"),
    ];
    for (name, data) in inputs {
        let tape = open(name, data);
        #[cfg(target_os = "linux")]
        if crate::platform::is_wayland() {
            assert!(tape.is_err());
            continue;
        }
        assert_eq!(
            tape.unwrap().events,
            vec![
                (0, Action::Move(12, 34)),
                (0, Action::Button(3, true)),
                (0, Action::Button(3, false))
            ]
        );
    }
}

#[test]
fn ahk_versions_and_jitbit_agree_on_shortcuts() {
    let v1 = open(
        "one.AHK",
        b"; copy\nSend, ^c\nSleep, 125\nSendInput, {Tab 2}\nReturn",
    )
    .unwrap();
    let v2 = open(
        "two.ahk",
        b"\xef\xbb\xbf#Requires AutoHotkey v2.0\nSend \"^c\"\nSleep 125\nSend \"{Tab 2}\"",
    )
    .unwrap();
    let mcr=open("copy.mcr",b"Keyboard : ControlLeft : KeyDown\nKeyboard : C : KeyPress\nKeyboard : ControlLeft : KeyUp\nDELAY : 125\nKeyboard : Tab : KeyPress\nKeyboard : Tab : KeyPress").unwrap();
    let wrapped = open(
        "wrapped.ahk",
        br#"F2::
{
    Send "^c"
    Sleep 125
    Send "{Tab 2}"
}"#,
    )
    .unwrap();
    assert_eq!(v1.events, wrapped.events);
    assert!(open("bad.ahk", b"F2::Send a\nF3::Send b").is_err());
    assert!(open("var.ahk", b"#Requires AutoHotkey v2.0\nSend variable").is_err());
    assert_eq!(v1.events, v2.events);
    assert_eq!(v1.events, mcr.events);
    assert_eq!(mcr.events.len(), 8);
    assert_eq!(mcr.events[4].0, 125);
    assert_eq!(mcr.duration_ms, 125);
    assert_eq!(keys::evdev(b'C'), Some(46));
    assert_eq!(keys::evdev(162), Some(29));
    assert_eq!(keys::evdev(9), Some(15));
}

#[test]
fn text_and_current_pointer_work_without_screen_coordinates() {
    let wide: Vec<_> = "\u{feff}TYPE TEXT : Hi!\r\nMouse : 0 : 0 : Click : 0 : 1 : 0"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let mcr = open("test.mcr", &wide).unwrap();
    let ahk = open("test.ahk", b"SendText \"Hi!\"\nClick").unwrap();
    assert_eq!(mcr.events, ahk.events);
    assert_eq!(ahk.events.len(), 12);
    assert_eq!(ahk.events[10].1, Action::Button(1, true));
    assert_eq!(keys::printable('?').unwrap(), (191, true));
    assert_eq!(keys::printable('z').unwrap(), (90, false));
    assert_eq!(
        open("shift.ahk", b"Send +{!}").unwrap().events,
        open("literal.ahk", b"SendText !").unwrap().events
    );
}

#[test]
fn field_limits_do_not_truncate_commands_or_literal_text() {
    let mcr = open(
        "test.mcr",
        b"TyPe TeXt : a : b : c : d : e : f : g\nKeyboard : B : KEYpress",
    )
    .unwrap();
    let ahk = open(
        "test.ahk",
        b"#rEQuiRes AutoHotKey V2.0\nSENDtext \"a : b : c : d : e : f : g\"\nSeNd \"{b DOWN}{b Up}\"",
    )
    .unwrap();
    assert_eq!(mcr.events, ahk.events);
    for (name, line) in [
        ("test.mcr", "Mouse : 0 : 0 : Click : 0 : 1 : 0 : extra"),
        ("test.mcr", "Keyboard : B : KeyPress : extra"),
        ("test.ahk", "Click 1, 2, Right, 3, extra"),
        ("test.ahk", "MouseMove 1, 2, 0, extra"),
        ("test.ahk", "#Requires AutoHotkey V2.0\nSEND unquoted"),
    ] {
        assert!(open(name, line.as_bytes()).is_err(), "{line}");
    }
}

#[test]
fn repeats_preserve_press_order_and_time() {
    let pairs = open("test.ahk", b"Click 0\nSleep 9\nSend {x 2}\nClick Right 2").unwrap();
    let key = open("key.ahk", b"Sleep 9\nSend {x down}{x up}").unwrap();
    assert_eq!(pairs.events[..4], key.events.repeat(2));
    let click = [(9, Action::Button(3, true)), (9, Action::Button(3, false))];
    assert_eq!(pairs.events[4..], click.repeat(2));
}

#[test]
fn repeats_fit_the_remaining_event_budget() {
    for command in ["Click 60000", "Send {x 60000}"] {
        assert_eq!(open("test.ahk", command.as_bytes()).unwrap().events.len(), MAX_EVENTS);
        assert!(open("test.ahk", format!("Send a\n{command}").as_bytes()).is_err());
    }
    assert!(open("test.ahk", &[255, 254, 0, 216]).is_err());
}

#[test]
fn reject_unsupported_commands_or_expansion_without_partial_import() {
    for line in [
        "Run calc",
        "Loop 3",
        "Send, %name%",
        "Send \"^\"",
        "Send {F10}",
        "Send {x 4294967295}",
        "Sleep 3600001",
        "Click 4294967295",
        "Send {BadKey}",
        "Send \"a\" . variable",
        "ExitApp",
        "Return\nSend a",
        "CoordMode, Mouse, Relative",
    ] {
        let error = open("test.ahk", format!("Send a\n{line}").as_bytes()).unwrap_err();
        assert!(error.to_string().starts_with("Line "), "{error}");
    }
    assert!(open("test.mcr", b"TYPE TEXT : abc\nSET CLIPBOARD : x").is_err());
    assert!(open("test.rec", &rec(&[[0x100, 0x79, 0, 10]])).is_err());
    assert!(open("test.ahk", &[255, 254, 1]).is_err());
}

#[test]
fn save_preserves_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.ahk");
    fs::write(&path, "Send a").unwrap();
    let tape = Tape::open(
        &path,
        crate::Preferences::default().key(crate::Binding::Stop),
    )
    .unwrap();
    assert!(tape.save(&path).is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "Send a");
    let native = dir.path().join("demo.taskcraft");
    tape.save(&native).unwrap();
    assert_eq!(
        Tape::open(
            &native,
            crate::Preferences::default().key(crate::Binding::Stop)
        )
        .unwrap()
        .events,
        tape.events
    );
}

#[test]
#[ignore = "Set TASKCRAFT_REC_SAMPLE to the anivers-farm.rec fixture on Windows or X11"]
fn tiny_task_external_recording() {
    let path = std::env::var_os("TASKCRAFT_REC_SAMPLE").unwrap();
    let bytes = fs::read(path).unwrap();
    assert_eq!(bytes.len(), 7448 * 20);
    let tape = open("sample.rec", &bytes).unwrap();
    assert_eq!(tape.duration_ms, 375563);
    assert_eq!(tape.events.len(), 7448 + 61);
    assert_eq!(tape.events[0], (0, Action::Move(1233, 447)));
    assert_eq!(
        tape.events
            .iter()
            .filter(|e| e.1 == Action::Button(1, true))
            .count(),
        575
    );
}
