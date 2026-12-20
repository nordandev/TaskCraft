// Made by Nordan
use crate::{Message, Result};
use aws_lc_rs::digest;
use iced::{Task, futures::channel::oneshot};
use semver::Version;
use std::{sync::Arc, time::Duration};

#[cfg_attr(windows, path = "updates/windows.rs")]
#[cfg_attr(target_os = "linux", path = "updates/linux.rs")]
mod platform;

const API: &str = "https://api.github.com/repos/nordandev/TaskCraft/releases";
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    #[default]
    Off,
    Checking,
    Current,
    Available(Asset),
    Downloading,
    Ready(Arc<Package>),
    Failed,
    InstallFailed,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Asset {
    id: u64,
    name: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct Package {
    target: platform::Target,
    bytes: Vec<u8>,
}

impl Package {
    pub fn install(&self) -> Result<()> {
        if self.target != platform::Target::detect()? {
            return Err("Installation changed.".into());
        }
        self.target.install(&self.bytes)
    }
}

fn background(id: u64, work: impl FnOnce() -> Status + Send + 'static) -> Task<Message> {
    let (tx, rx) = oneshot::channel();
    let _ = std::thread::Builder::new().spawn(move || {
        let _ = tx.send(work());
    });
    Task::perform(rx, move |result| {
        Message::Checked(id, result.unwrap_or(Status::Failed))
    })
}

pub fn check(id: u64) -> Task<Message> {
    background(id, || fetch().unwrap_or(Status::Failed))
}

pub fn download(id: u64, asset: Asset) -> Task<Message> {
    background(id, move || match prepare(&asset) {
        Ok(package) => Status::Ready(Arc::new(package)),
        Err(_) => Status::InstallFailed,
    })
}

fn get(url: &str, accept: &str, seconds: u64) -> Result<ureq::http::Response<ureq::Body>> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(seconds)))
        .https_only(true)
        .max_redirects(0)
        .build();
    Ok(ureq::Agent::new_with_config(config)
        .get(url)
        .header("User-Agent", "TaskCraft")
        .header("Accept", accept)
        .call()?)
}

fn fetch() -> Result<Status> {
    let mut response = get(&format!("{API}/latest"), "application/vnd.github+json", 10)?;
    if response.status() != 200 {
        return Err("Update check failed.".into());
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()?;
    compare(
        &body,
        env!("CARGO_PKG_VERSION"),
        platform::Target::detect()?.suffix(),
    )
}

fn compare(body: &str, current: &str, suffix: &str) -> Result<Status> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
        draft: bool,
        prerelease: bool,
        #[serde(default)]
        assets: Vec<Asset>,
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
    if !version.cmp_precedence(&Version::parse(current)?).is_gt() {
        return Ok(Status::Current);
    }
    let name = format!("TaskCraft-{version}-{suffix}");
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == name)
        .ok_or("Missing update package.")?;
    if !(1..=MAX_BYTES).contains(&asset.size) || asset.digest.is_none() {
        return Err("Missing update size or digest.".into());
    }
    Ok(Status::Available(asset))
}

fn asset_redirect(url: &str) -> bool {
    url.starts_with("https://release-assets.githubusercontent.com/")
        || url.starts_with("https://objects.githubusercontent.com/")
}

fn sha256(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut hash = String::with_capacity(64);
    for byte in digest::digest(&digest::SHA256, bytes).as_ref() {
        write!(hash, "{byte:02x}").unwrap();
    }
    hash
}

fn verify(asset: &Asset, bytes: &[u8]) -> Result<()> {
    let hash = format!("sha256:{}", sha256(bytes));
    if bytes.len() as u64 != asset.size || asset.digest.as_ref() != Some(&hash) {
        return Err("Update verification failed.".into());
    }
    Ok(())
}

fn prepare(asset: &Asset) -> Result<Package> {
    let target = platform::Target::detect()?;
    if !asset.name.ends_with(&format!("-{}", target.suffix())) {
        return Err("Installation changed.".into());
    }
    let accept = "application/octet-stream";
    let mut response = get(&format!("{API}/assets/{}", asset.id), accept, 90)?;
    if response.status() == 302 {
        let url = response
            .headers()
            .get("Location")
            .ok_or("Missing download URL.")?
            .to_str()?;
        if !asset_redirect(url) {
            return Err("Unexpected download location.".into());
        }
        response = get(url, accept, 90)?;
    }
    if response.status() != 200 {
        return Err("Download failed.".into());
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(asset.size)
        .read_to_vec()?;
    verify(asset, &bytes)?;
    Ok(Package { target, bytes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> String {
        format!(
            r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[
            {{"name":"TaskCraft-0.10.0-test","id":9,"size":3,
            "digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}]}}"#
        )
    }

    #[test]
    fn only_newer_stable_releases_match_the_requested_package() {
        let check = |tag: &str| compare(&release(tag), "0.2.0", "test");
        assert!(check(&format!("1.0.0+{}", "x".repeat(64))).is_err());
        for tag in ["v0.10.0", "0.10.0", "0.10.0+build"] {
            assert!(matches!(check(tag), Ok(Status::Available(_))));
        }
        for tag in ["0.1.1", "0.2.0", "0.2.0+build"] {
            assert_eq!(check(tag).unwrap(), Status::Current);
        }
        for tag in ["0.3.0-beta", "bad", "1.0.0/other", "0.11.0"] {
            assert!(check(tag).is_err());
        }
        let body = release("0.10.0");
        assert!(compare(&body, "0.2.0", "other").is_err());
        for key in ["draft", "prerelease"] {
            let invalid = body.replace(&format!(r#""{key}":false"#), &format!(r#""{key}":true"#));
            assert!(compare(&invalid, "0.2.0", "test").is_err());
        }
        assert!(
            compare(
                &body.replace("\"size\":3", "\"size\":999999999"),
                "0.2.0",
                "test"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_wrong_size_digest_and_untrusted_redirects() {
        let Status::Available(mut asset) = compare(&release("0.10.0"), "0.3.0", "test").unwrap()
        else {
            panic!()
        };
        verify(&asset, b"abc").unwrap();
        assert!(verify(&asset, b"abd").is_err());
        asset.size += 1;
        assert!(verify(&asset, b"abc").is_err());
        assert!(asset_redirect(
            "https://release-assets.githubusercontent.com/a"
        ));
        assert!(!asset_redirect(
            "http://release-assets.githubusercontent.com/a"
        ));
        assert!(!asset_redirect(
            "https://release-assets.githubusercontent.com.evil.example/a"
        ));
    }
}
