// Made by Nordan
use crate::{Message, Result};
use iced::{Task, futures::channel::oneshot};
use semver::Version;
use std::time::Duration;

const API: &str = "https://api.github.com/repos/nordandev/TaskCraft/releases/latest";
const RELEASES: &str = "https://github.com/nordandev/TaskCraft/releases/latest";

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    #[default]
    Off,
    Checking,
    Current,
    Available(Version),
    Failed,
}

pub fn check(id: u64) -> Task<Message> {
    let (tx, rx) = oneshot::channel();
    let _ = std::thread::Builder::new().spawn(move || {
        let _ = tx.send(fetch().unwrap_or(Status::Failed));
    });
    Task::perform(rx, move |result| {
        Message::Checked(id, result.unwrap_or(Status::Failed))
    })
}

fn fetch() -> Result<Status> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .max_redirects(0)
        .build();
    let mut response = ureq::Agent::new_with_config(config)
        .get(API)
        .header("User-Agent", "TaskCraft")
        .header("Accept", "application/vnd.github+json")
        .call()?;
    if !response.status().is_success() {
        return Err("Update check failed.".into());
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()?;
    compare(&body, env!("CARGO_PKG_VERSION"))
}

fn compare(body: &str, current: &str) -> Result<Status> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
        draft: bool,
        prerelease: bool,
    }
    let release: Release = serde_json::from_str(body)?;
    let tag = release.tag_name.as_str();
    if tag.len() > 64 {
        return Err("Release tag too long.".into());
    }
    let mut version = Version::parse(tag.strip_prefix('v').unwrap_or(tag))?;
    version.build = semver::BuildMetadata::EMPTY;
    if release.draft || release.prerelease || !version.pre.is_empty() {
        return Err("Expected a stable release.".into());
    }
    if version.cmp_precedence(&Version::parse(current)?).is_gt() {
        Ok(Status::Available(version))
    } else {
        Ok(Status::Current)
    }
}

#[cfg(windows)]
pub fn open() -> Result<()> {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    use windows::core::{HSTRING, w};
    // Only the fixed project URL can reach the shell.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(RELEASES),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        return Err("Could not open GitHub.".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn open() -> Result<()> {
    let mut child = std::process::Command::new("xdg-open")
        .arg(RELEASES)
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_stable_releases_trigger_a_notification() {
        let check = |tag: &str| {
            compare(
                &format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false}}"#),
                "0.2.0",
            )
        };
        assert!(check(&format!("1.0.0+{}", "x".repeat(64))).is_err());
        for tag in ["v0.10.0", "0.10.0", "0.10.0+build"] {
            assert_eq!(
                check(tag).unwrap(),
                Status::Available(Version::new(0, 10, 0))
            );
        }
        for tag in ["0.1.1", "0.2.0", "0.2.0+build"] {
            assert_eq!(check(tag).unwrap(), Status::Current);
        }
        for tag in ["0.3.0-beta", "bad", "1.0.0/other"] {
            assert!(check(tag).is_err());
        }
        assert!(
            compare(
                r#"{"tag_name":"1.0.0","draft":true,"prerelease":false}"#,
                "0.2.0"
            )
            .is_err()
        );
        assert!(
            compare(
                r#"{"tag_name":"1.0.0","draft":false,"prerelease":true}"#,
                "0.2.0"
            )
            .is_err()
        );
    }
}
