// Made by Nordan
use backhand::{FilesystemCompressor, FilesystemWriter, NodeHeader, compression::Compressor};
use flate2::{Compression, write::GzEncoder};
use std::{
    env,
    fs::{self, File},
    io,
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let binary = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .expect("Pass the Linux executable");
    let base = concat!(
        "dist/TaskCraft-",
        env!("CARGO_PKG_VERSION"),
        "-linux-x86_64"
    );
    fs::create_dir_all("dist")?;
    let mut image = FilesystemWriter::default();
    image.set_root_mode(0o755);
    image.set_compressor(FilesystemCompressor::new(Compressor::Gzip, None)?);
    let mut archive = tar::Builder::new(GzEncoder::new(
        File::create(format!("{base}.tar.gz"))?,
        Compression::best(),
    ));
    for (path, name, mode) in [
        (binary, "AppRun", 0o755),
        ("LICENSE".into(), "LICENSE", 0o644),
        (
            "assets/fonts/JetBrainsMono-OFL.txt".into(),
            "JetBrainsMono-OFL.txt",
            0o644,
        ),
        (
            "assets/fonts/NerdFonts-LICENSE.txt".into(),
            "NerdFonts-LICENSE.txt",
            0o644,
        ),
        ("assets/Bielik.svg".into(), "TaskCraft.svg", 0o644),
        (
            "packaging/TaskCraft.desktop".into(),
            "TaskCraft.desktop",
            0o644,
        ),
    ] {
        image.push_file_from_path(
            &path,
            name,
            NodeHeader {
                permissions: mode,
                ..Default::default()
            },
        )?;
        if !matches!(name, "TaskCraft.svg" | "TaskCraft.desktop") {
            let file = File::open(path)?;
            let mut header = tar::Header::new_gnu();
            header.set_mode(mode.into());
            header.set_size(file.metadata()?.len());
            header.set_cksum();
            archive.append_data(
                &mut header,
                if name == "AppRun" { "taskcraft" } else { name },
                file,
            )?;
        }
    }
    archive.into_inner()?.finish()?;
    image.push_file_from_path(
        "packaging/AppImage-LICENSE.txt",
        "AppImage-LICENSE.txt",
        NodeHeader {
            permissions: 0o644,
            ..Default::default()
        },
    )?;
    image.push_symlink(
        "TaskCraft.svg",
        ".DirIcon",
        NodeHeader {
            permissions: 0o777,
            ..Default::default()
        },
    )?;
    let mut output = File::create(format!("{base}.AppImage"))?;
    let offset = io::copy(&mut File::open("target/runtime-x86_64")?, &mut output)?;
    image.write_with_offset(output, offset)?;
    Ok(())
}
