// Made by Nordan
use super::Result;
use std::{env, fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

#[derive(Debug, PartialEq)]
pub enum Target {
    Portable,
    Setup,
    Msi,
}

impl Target {
    pub fn detect() -> Result<Self> {
        let exe = env::current_exe()?.canonicalize()?;
        if let Ok(key) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"Software\Nordan.TaskCraft")
            && let Ok(path) = key.get_value::<String, _>("Executable")
            && PathBuf::from(path).canonicalize().as_ref().ok() == Some(&exe)
        {
            let bundle: String = key.get_value("Bundle")?;
            return Ok(if bundle.is_empty() {
                Self::Msi
            } else {
                Self::Setup
            });
        }
        Ok(Self::Portable)
    }

    pub fn suffix(&self) -> &'static str {
        match (self, cfg!(target_arch = "aarch64")) {
            (Self::Portable, false) => "x64-portable.exe",
            (Self::Portable, true) => "arm64-portable.exe",
            (Self::Setup, false) => "x64-setup.exe",
            (Self::Setup, true) => "arm64-setup.exe",
            (Self::Msi, false) => "x64.msi",
            (Self::Msi, true) => "arm64.msi",
        }
    }

    pub fn install(&self, bytes: &[u8]) -> Result<()> {
        let exe = env::current_exe()?;
        let temp = tempfile::tempdir()?;
        let package = temp.path().join(self.suffix());
        fs::write(&package, bytes)?;
        if *self == Self::Portable {
            self_replace::self_replace(&package)?;
            Command::new(exe).spawn()?;
            return Ok(());
        }

        // Windows Installer needs TaskCraft to exit before it can replace the executable.
        let system = PathBuf::from(env::var_os("SystemRoot").ok_or("Missing Windows directory.")?)
            .join("System32");
        Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
            .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
            .current_dir(&system)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("install.ps1"),
            ])
            .env("TC_PROCESS", std::process::id().to_string())
            .env("TC_PACKAGE", &package)
            .env("TC_HASH", super::sha256(bytes))
            .env("TC_APP", exe)
            .spawn()?;
        // The installer process owns the temporary directory from here on.
        let _ = temp.keep();
        Ok(())
    }
}
