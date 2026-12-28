// Made by Nordan
use iced::{widget::image::Handle, window};

struct Variant {
    size: u32,
    caption: &'static [u8],
    logo: &'static [u8],
    open: &'static [u8],
    midi: &'static [u8],
    save: &'static [u8],
    clear: &'static [u8],
    clicker: &'static [u8],
    back: &'static [u8],
    settings: &'static [u8],
    sun: &'static [u8],
    moon: &'static [u8],
}

macro_rules! variant {
    ($small:literal, $large:literal) => {
        Variant {
            size: $small,
            caption: include_bytes!(concat!(env!("OUT_DIR"), "/logo-", $small, ".rgba")),
            logo: include_bytes!(concat!(env!("OUT_DIR"), "/logo-", $large, ".rgba")),
            open: include_bytes!(concat!(env!("OUT_DIR"), "/open-", $small, ".alpha")),
            midi: include_bytes!(concat!(env!("OUT_DIR"), "/midi-", $small, ".alpha")),
            save: include_bytes!(concat!(env!("OUT_DIR"), "/save-", $small, ".alpha")),
            clear: include_bytes!(concat!(env!("OUT_DIR"), "/clear-", $small, ".alpha")),
            clicker: include_bytes!(concat!(env!("OUT_DIR"), "/clicker-", $small, ".alpha")),
            back: include_bytes!(concat!(env!("OUT_DIR"), "/back-", $small, ".alpha")),
            settings: include_bytes!(concat!(env!("OUT_DIR"), "/settings-", $small, ".alpha")),
            sun: include_bytes!(concat!(env!("OUT_DIR"), "/sun-", $small, ".alpha")),
            moon: include_bytes!(concat!(env!("OUT_DIR"), "/moon-", $small, ".alpha")),
        }
    };
}

const VARIANTS: &[Variant] = &[
    variant!(16, 32),
    variant!(20, 40),
    variant!(24, 48),
    variant!(28, 56),
    variant!(32, 64),
    variant!(40, 80),
    variant!(48, 96),
];

fn variant(scale: f32) -> &'static Variant {
    let px = (16.0 * scale).round() as u32;
    VARIANTS.iter().min_by_key(|v| v.size.abs_diff(px)).unwrap()
}

pub struct Icons {
    pub logo: Handle,
    pub dark: Toolbar,
    pub light: Toolbar,
}

pub struct Toolbar {
    pub open: Handle,
    pub save: Handle,
    pub clear: Handle,
    pub clicker: Handle,
    pub back: Handle,
    pub midi: Handle,
    pub settings: Handle,
    pub sun: Handle,
    pub moon: Handle,
}

impl Icons {
    pub fn new(scale: f32) -> Self {
        let v = variant(scale);
        let toolbar = |[r, g, b]: [u8; 3]| {
            let tinted = |mask: &[u8]| {
                let rgba: Vec<_> = mask.iter().flat_map(|&a| [r, g, b, a]).collect();
                Handle::from_rgba(v.size, v.size, rgba)
            };
            Toolbar {
                open: tinted(v.open),
                save: tinted(v.save),
                clear: tinted(v.clear),
                clicker: tinted(v.clicker),
                back: tinted(v.back),
                midi: tinted(v.midi),
                settings: tinted(v.settings),
                sun: tinted(v.sun),
                moon: tinted(v.moon),
            }
        };
        Self {
            logo: Handle::from_rgba(v.size * 2, v.size * 2, v.logo),
            dark: toolbar([245, 246, 248]),
            light: toolbar([23, 28, 38]),
        }
    }

    pub fn window(scale: f32) -> window::Icon {
        let v = variant(scale);
        let (size, rgba) = if cfg!(windows) {
            (v.size, v.caption)
        } else {
            let large = variant(scale.max(2.0));
            (large.size * 2, large.logo)
        };
        window::icon::from_rgba(rgba.to_vec(), size, size).expect("Invalid embedded icon")
    }
}

#[test]
fn icons_match_monitor_scale() {
    for v in VARIANTS {
        let pixels = (v.size * v.size) as usize;
        assert_eq!(v.logo.len(), pixels * 16);
        assert_eq!(v.caption.len(), pixels * 4);
        for icon in [v.logo, v.caption] {
            assert_eq!(icon[3], 0);
            assert!(
                icon.as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] > 0 && p[3] < 255)
            );
        }
        for mask in [
            v.open, v.save, v.clear, v.clicker, v.back, v.midi, v.settings, v.sun, v.moon,
        ] {
            assert_eq!(mask.len(), pixels);
            assert_eq!(mask[0], 0);
            assert!(mask.iter().any(|&a| a > 0 && a < 255));
        }
    }
    assert_eq!(variant(1.0).size, 16);
    assert_eq!(variant(1.25).size, 20);
    assert_eq!(variant(1.5).size, 24);
    assert_eq!(variant(2.0).size, 32);
}
