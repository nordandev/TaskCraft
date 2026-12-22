// Made by Nordan
use super::{MAX_BYTES, Result};
use std::{
    env, fs,
    io::{Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, PartialEq)]
pub enum Target {
    AppImage(PathBuf),
    Binary(PathBuf),
}

impl Target {
    pub fn detect() -> Result<Self> {
        if !cfg!(target_arch = "x86_64") {
            return Err("No Linux package for this processor.".into());
        }
        let exe = env::current_exe()?;
        if let (Some(dir), Some(image)) = (env::var_os("APPDIR"), env::var_os("APPIMAGE"))
            && Path::new(&dir).join("AppRun").canonicalize().ok().as_ref() == Some(&exe)
        {
            let path = PathBuf::from(image);
            if !path.is_absolute() || path.is_symlink() || !is_appimage(&path)? {
                return Err("Invalid AppImage path.".into());
            }
            return Ok(Self::AppImage(path));
        }
        Ok(Self::Binary(exe))
    }

    pub fn suffix(&self) -> &'static str {
        match self {
            Self::AppImage(_) => "linux-x86_64.AppImage",
            Self::Binary(_) => "linux-x86_64.tar.gz",
        }
    }

    pub fn install(&self, bytes: &[u8]) -> Result<()> {
        let path = self.replace(bytes)?;
        Command::new(path)
            .env_remove("APPIMAGE")
            .env_remove("APPDIR")
            .spawn()?;
        Ok(())
    }

    fn replace(&self, bytes: &[u8]) -> Result<&Path> {
        let path = match self {
            Self::Binary(path) | Self::AppImage(path) => path,
        };
        let mode = fs::metadata(path)?.permissions().mode() & 0o777;
        let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing directory.")?)?;
        match self {
            Self::AppImage(_) => {
                file.write_all(bytes)?;
                if !is_appimage(file.path())? {
                    return Err("Invalid AppImage.".into());
                }
            }
            Self::Binary(_) => {
                let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
                for entry in archive.entries()? {
                    let mut entry = entry?;
                    if entry.path()?.as_ref() != Path::new("taskcraft") {
                        continue;
                    }
                    if !entry.header().entry_type().is_file()
                        || !(1..=MAX_BYTES).contains(&entry.size())
                    {
                        return Err("Invalid executable in update.".into());
                    }
                    std::io::copy(&mut entry, &mut file)?;
                    break;
                }
                let mut magic = [0; 4];
                fs::File::open(file.path())?.read_exact(&mut magic)?;
                if magic != *b"\x7fELF" {
                    return Err("Missing TaskCraft executable.".into());
                }
            }
        }
        file.as_file()
            .set_permissions(fs::Permissions::from_mode(mode))?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(path)
    }
}

fn is_appimage(path: &Path) -> Result<bool> {
    let mut magic = [0; 11];
    fs::File::open(path)?.read_exact(&mut magic)?;
    Ok(magic.starts_with(b"\x7fELF") && &magic[8..] == b"AI\x02")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires previous and current packages from .github/ci/linux.sh"]
    fn packaged_linux_updates() {
        let version = env!("CARGO_PKG_VERSION");
        let stem = format!("dist/TaskCraft-{version}-linux-x86_64");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("taskcraft");
        let binary = fs::read("target/release/taskcraft").unwrap();
        let image = fs::read(format!("{stem}.AppImage")).unwrap();
        let archive = fs::read(format!("{stem}.tar.gz")).unwrap();
        let previous = env::var("PREVIOUS").unwrap();
        let old_image = format!("previous/TaskCraft-{previous}-linux-x86_64.AppImage");
        for (target, old, package, expected) in [
            (Target::Binary(path.clone()), "previous/taskcraft", &archive, &binary),
            (Target::AppImage(path.clone()), old_image.as_str(), &image, &image),
        ] {
            fs::copy(old, &path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            target.replace(package).unwrap();
            assert!(fs::read(&path).unwrap() == *expected);
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o755);
        }
    }

    #[test]
    fn updates_only_the_executable_and_preserves_its_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("taskcraft");
        fs::write(&path, "original").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o750)).unwrap();
        let binary = Target::Binary(path.clone());
        assert!(binary.replace(b"broken").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"original");
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            Default::default(),
        ));
        let mut header = tar::Header::new_gnu();
        header.set_size(4);
        tar.append_data(&mut header, "taskcraft", &b"\x7fELF"[..])
            .unwrap();
        binary
            .replace(&tar.into_inner().unwrap().finish().unwrap())
            .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"\x7fELF");
        let image = Target::AppImage(path.clone());
        assert!(image.replace(b"broken").is_err());
        let bytes = b"\x7fELF1234AI\x02";
        image.replace(bytes).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o750
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
