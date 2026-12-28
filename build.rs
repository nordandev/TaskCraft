// Made by Nordan
use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};

fn render(tree: &usvg::Tree, size: u32) -> tiny_skia::Pixmap {
    let factor = if size <= 96 { 8 } else { 4 };
    let side = size * factor;
    let mut source = tiny_skia::Pixmap::new(side, side).unwrap();
    let scale = side as f32 / tree.size().width();
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut source.as_mut(),
    );
    let mut icon = tiny_skia::Pixmap::new(size, size).unwrap();
    let samples = factor * factor;
    for (i, dst) in icon
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x = i as u32 % size * factor;
        let y = i as u32 / size * factor;
        let mut sum = [0; 4];
        for row in y..y + factor {
            let start = ((row * side + x) * 4) as usize;
            for pixel in source.data()[start..start + factor as usize * 4]
                .as_chunks::<4>()
                .0
            {
                for (total, byte) in sum.iter_mut().zip(pixel) {
                    *total += u32::from(*byte);
                }
            }
        }
        *dst = sum.map(|n| ((n + samples / 2) / samples) as u8);
    }
    icon
}

fn rgba(pixmap: &tiny_skia::Pixmap) -> Vec<u8> {
    pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let p = pixel.demultiply();
            [p.red(), p.green(), p.blue(), p.alpha()]
        })
        .collect()
}

fn main() {
    println!("cargo:rerun-if-changed=assets/Bielik.svg");

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let tree =
        usvg::Tree::from_data(include_bytes!("assets/Bielik.svg"), &Default::default()).unwrap();
    for name in ["sun", "moon", "open", "save", "clear", "clicker", "back", "midi", "settings"] {
        let path = format!("assets/{name}.svg");
        println!("cargo:rerun-if-changed={path}");
        let svg = usvg::Tree::from_data(&fs::read(path).unwrap(), &Default::default()).unwrap();
        for size in [16, 20, 24, 28, 32, 40, 48] {
            let mask: Vec<_> = render(&svg, size)
                .pixels()
                .iter()
                .map(|p| p.alpha())
                .collect();
            fs::write(out.join(format!("{name}-{size}.alpha")), mask).unwrap();
        }
    }
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let sizes = [16u32, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 128, 256];
    let mut icon = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    for size in sizes {
        if !windows && size > 96 {
            break;
        }
        let pixels = render(&tree, size);
        if size <= 96 {
            fs::write(out.join(format!("logo-{size}.rgba")), rgba(&pixels)).unwrap();
        }
        if !windows {
            continue;
        }
        let png = pixels.encode_png().unwrap();
        let offset = 6 + 16 * sizes.len() + images.len();
        icon.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        icon.extend((png.len() as u32).to_le_bytes());
        icon.extend((offset as u32).to_le_bytes());
        images.extend(png);
    }
    if !windows {
        return;
    }
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    icon.extend(images);
    let path = out.join("taskcraft.ico");
    fs::write(&path, icon).unwrap();
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("ProductName", "TaskCraft")
        .set("FileDescription", "TaskCraft")
        .set("CompanyName", "Nordan")
        .set("LegalCopyright", "Copyright (c) 2026 Nordan. MIT License.")
        .set("OriginalFilename", "taskcraft.exe")
        .compile()
        .expect("Windows resources");
}
