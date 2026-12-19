// Made by Nordan
use crate::Result;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub fn handle() -> bool {
    let Some(arg) = env::args_os().nth(1) else {
        return false;
    };
    let installing = arg == "--install";
    let purge = arg == "--purge-data";
    if !installing && !purge && arg != "--uninstall" {
        return false;
    }
    match if purge {
        crate::settings::clear()
    } else {
        run(installing)
    } {
        Ok(()) => true,
        Err(e) => {
            #[cfg(windows)]
            rfd::MessageDialog::new()
                .set_title("TaskCraft")
                .set_description(e.to_string())
                .set_level(rfd::MessageLevel::Error)
                .show();
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}

fn run(installing: bool) -> Result<()> {
    let current = env::current_exe()?;
    let target = system::target()?;
    if !installing {
        if target.is_symlink() || current.canonicalize()? != target.canonicalize()? {
            return Err("Run --uninstall from the installed copy of TaskCraft.".into());
        }
        crate::settings::clear()?;
        return system::uninstall(&target);
    }
    let dir = target.parent().ok_or("Missing installation directory.")?;
    fs::create_dir_all(dir)?;
    let temp = tempfile::NamedTempFile::new_in(dir)?;
    fs::copy(current, temp.path())?;
    temp.persist_noclobber(&target).map_err(|e| {
        if e.error.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "TaskCraft already exists. Uninstall it before reinstalling.",
            )
        } else {
            e.error
        }
    })?;
    if let Err(e) = system::register(&target) {
        fs::remove_file(&target)?;
        return Err(e);
    }
    Ok(())
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use std::io::Write;

    fn home() -> Result<PathBuf> {
        env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| "HOME must be an absolute path.".into())
    }

    pub fn target() -> Result<PathBuf> {
        Ok(home()?.join(".local/bin/taskcraft"))
    }

    fn files() -> Result<[PathBuf; 2]> {
        let data = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or(home()?.join(".local/share"));
        Ok([
            data.join("icons/hicolor/scalable/apps/dev.nordan.TaskCraft.svg"),
            data.join("applications/dev.nordan.TaskCraft.desktop"),
        ])
    }

    fn write_new(path: &Path, contents: &[u8]) -> Result<()> {
        let dir = path.parent().ok_or("Invalid installation path.")?;
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(contents)?;
        file.persist_noclobber(path)?;
        Ok(())
    }

    pub fn register(target: &Path) -> Result<()> {
        let [icon, desktop] = files()?;
        let path = target.to_str().ok_or("Invalid executable path.")?;
        if path.contains(['\n', '\r', '"', '\\', '$', char::from(96)]) {
            return Err("Unsupported character in the desktop launcher path.".into());
        }
        let path = path.replace('%', "%%");
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=TaskCraft\nExec=\"{path}\"\nIcon=dev.nordan.TaskCraft\nTerminal=false\nCategories=Utility;\n"
        );
        write_new(&icon, include_bytes!("../assets/Bielik.svg"))?;
        if let Err(e) = write_new(&desktop, entry.as_bytes()) {
            remove_file(&icon)?;
            return Err(e);
        }
        Ok(())
    }

    pub fn uninstall(target: &Path) -> Result<()> {
        for file in files()? {
            remove_file(&file)?;
        }
        remove_file(target)?;
        Ok(())
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use windows::{
        Win32::{
            System::Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize, IPersistFile,
            },
            UI::Shell::{IShellLinkW, ShellLink},
        },
        core::{HSTRING, Interface},
    };
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, REG_CREATED_NEW_KEY},
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Nordan.TaskCraft";

    fn folder(name: &str) -> Result<PathBuf> {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| format!("{name} must be an absolute path.").into())
    }

    pub fn target() -> Result<PathBuf> {
        Ok(folder("LOCALAPPDATA")?.join(r"Programs\TaskCraft.exe"))
    }

    fn shortcut() -> Result<PathBuf> {
        Ok(folder("APPDATA")?.join(r"Microsoft\Windows\Start Menu\Programs\TaskCraft.lnk"))
    }

    fn create_link(target: &Path, path: &Path) -> Result<()> {
        if path.try_exists()? {
            return Err("A TaskCraft shortcut already exists.".into());
        }
        // SAFETY: all COM interfaces are dropped in the closure before uninitialization.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let result = (|| -> Result<()> {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                link.SetPath(&HSTRING::from(target.as_os_str()))?;
                let file: IPersistFile = link.cast()?;
                file.Save(&HSTRING::from(path.as_os_str()), true)?;
                Ok(())
            })();
            CoUninitialize();
            result
        }
    }

    pub fn register(target: &Path) -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, disposition) = hkcu.create_subkey(KEY)?;
        if !matches!(disposition, REG_CREATED_NEW_KEY) {
            return Err("TaskCraft is already registered.".into());
        }
        let result = (|| -> Result<()> {
            let path = target.to_str().ok_or("Invalid installation path.")?;
            key.set_value("DisplayName", &"TaskCraft")?;
            key.set_value("Publisher", &"Nordan")?;
            key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"))?;
            key.set_value("DisplayIcon", &path)?;
            key.set_value("UninstallString", &format!("\"{path}\" --uninstall"))?;
            key.set_value("NoModify", &1u32)?;
            key.set_value("NoRepair", &1u32)?;
            create_link(target, &shortcut()?)
        })();
        if result.is_err() {
            hkcu.delete_subkey(KEY)?;
        }
        result
    }

    pub fn uninstall(_target: &Path) -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        remove_file(&shortcut()?)?;
        match hkcu.delete_subkey(KEY) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => (),
        }
        self_replace::self_delete()?;
        Ok(())
    }
}
