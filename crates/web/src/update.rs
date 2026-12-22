//! Finding newer releases, and updating an install made from the release downloads.
//!
//! Docker installs update by pulling the new image instead, so the command refuses to run there.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use laravel::console::Console;
use laravel::http::client;
use laravel::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};

pub const REPOSITORY: &str = "thesoftpulze/agent-hub";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// The programs in each release download, installed side by side.
const PROGRAMS: [&str; 2] = ["agent-hub", "agentctl"];
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Whether the hub runs in a container, where the image is updated instead.
pub fn in_docker() -> bool {
    Path::new("/.dockerenv").exists()
}

/// The version of the latest release on GitHub, without the leading `v`.
pub async fn latest() -> laravel::Result<String> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }
    let release: Release = client::get(format!(
        "https://api.github.com/repos/{REPOSITORY}/releases/latest"
    ))
    .header("user-agent", "agent-hub")
    .accept_json()
    .timeout(15.seconds())
    .ensure_successful()
    .await?
    .json()?;
    Ok(release.tag_name.trim_start_matches('v').to_owned())
}

/// Whether `candidate` is a later version than `current`, comparing `major.minor.patch`.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    let parts = |version: &str| -> Vec<u64> {
        version
            .split(['.', '-', '+'])
            .take(3)
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    parts(candidate) > parts(current)
}

/// The release download for this computer, such as `agent-hub-linux-amd64.tar.gz`.
pub fn archive_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("agent-hub-linux-amd64.tar.gz"),
        ("linux", "aarch64") => Some("agent-hub-linux-arm64.tar.gz"),
        _ => None,
    }
}

/// What Settings shows about updates.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    current: &'static str,
    latest: Option<String>,
    available: bool,
    docker: bool,
    /// True when `AGENT_HUB_UPDATE_CHECK=off`.
    disabled: bool,
    error: Option<String>,
}

/// Asks GitHub at most once a day, and remembers the answer in between.
#[derive(Default)]
pub struct UpdateCheck {
    last: Mutex<Option<(Instant, Status)>>,
}

impl UpdateCheck {
    pub async fn status(&self) -> Status {
        let docker = in_docker();
        if std::env::var("AGENT_HUB_UPDATE_CHECK").is_ok_and(|value| value == "off") {
            return Status {
                current: CURRENT,
                latest: None,
                available: false,
                docker,
                disabled: true,
                error: None,
            };
        }
        if let Some((when, status)) = &*self.lock()
            && when.elapsed() < CHECK_EVERY
        {
            return status.clone();
        }
        let status = match latest().await {
            Ok(latest) => Status {
                current: CURRENT,
                available: is_newer(&latest, CURRENT),
                latest: Some(latest),
                docker,
                disabled: false,
                error: None,
            },
            Err(error) => Status {
                current: CURRENT,
                latest: None,
                available: false,
                docker,
                disabled: false,
                error: Some(error.to_string()),
            },
        };
        // A failed check is tried again on the next visit instead of being remembered.
        if status.error.is_none() {
            *self.lock() = Some((Instant::now(), status.clone()));
        }
        status
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(Instant, Status)>> {
        self.last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Update Agent Hub and agentctl to the latest release.
#[derive(clap::Parser)]
#[command(name = "update")]
pub struct Update {
    /// Only say whether a newer release exists
    #[arg(long)]
    check: bool,
}

#[laravel::console::command]
impl Update {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        if in_docker() && !self.check {
            return Err(laravel::Error::msg(
                "Agent Hub runs in Docker here. Update it with `docker compose pull` \
                 and then `docker compose up --detach`.",
            ));
        }
        let latest = latest().await?;
        if !is_newer(&latest, CURRENT) {
            console.success(format!("Agent Hub {CURRENT} is up to date."));
            return Ok(());
        }
        if self.check {
            console.info(format!(
                "Agent Hub {latest} is available; you have {CURRENT}. Run `agent-hub update` to install it."
            ));
            return Ok(());
        }
        let archive = archive_name().ok_or_else(|| {
            laravel::Error::msg("release downloads are only made for Linux on Intel/AMD and ARM")
        })?;
        let folder = install_folder()?;
        console.info(format!("Downloading Agent Hub {latest}…"));
        let base = format!("https://github.com/{REPOSITORY}/releases/download/v{latest}");
        let bytes = download(&format!("{base}/{archive}")).await?;
        let sums = download(&format!("{base}/SHA256SUMS")).await?;
        verify(&bytes, &String::from_utf8_lossy(&sums), archive)?;
        install(&bytes, &folder)?;
        console.success(format!(
            "Updated to Agent Hub {latest}. Restart Agent Hub to start using it."
        ));
        Ok(())
    }
}

async fn download(url: &str) -> laravel::Result<Vec<u8>> {
    let response = client::get(url)
        .header("user-agent", "agent-hub")
        .timeout(5.minutes())
        .ensure_successful()
        .await?;
    Ok(response.bytes().to_vec())
}

/// The folder this program was started from, where both programs are replaced.
fn install_folder() -> laravel::Result<PathBuf> {
    let program = std::env::current_exe()?.canonicalize()?;
    program
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| laravel::Error::msg("can't tell which folder Agent Hub is installed in"))
}

/// Checks the download against its line in `SHA256SUMS`.
fn verify(bytes: &[u8], sums: &str, archive: &str) -> laravel::Result<()> {
    let expected = sums
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .find(|(_, name)| name.trim().trim_start_matches('*') == archive)
        .map(|(hash, _)| hash.to_ascii_lowercase())
        .ok_or_else(|| laravel::Error::msg(format!("SHA256SUMS doesn't list {archive}")))?;
    let actual = sha256(bytes);
    if actual == expected {
        Ok(())
    } else {
        Err(laravel::Error::msg(format!(
            "{archive} doesn't match its checksum, so nothing was changed"
        )))
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Unpacks next to the installed programs, then swaps each one in with a rename.
fn install(archive: &[u8], folder: &Path) -> laravel::Result<()> {
    let staging = tempfile::Builder::new()
        .prefix(".agent-hub-update-")
        .tempdir_in(folder)
        .map_err(|error| {
            laravel::Error::msg(format!(
                "can't write to {}: {error}. Run the update as the user who installed Agent Hub.",
                folder.display()
            ))
        })?;
    let file = staging.path().join("release.tar.gz");
    std::fs::write(&file, archive)?;
    let status = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(&file)
        .arg("-C")
        .arg(staging.path())
        .status()?;
    if !status.success() {
        return Err(laravel::Error::msg("the download couldn't be unpacked"));
    }
    for program in PROGRAMS {
        if !staging.path().join(program).is_file() {
            return Err(laravel::Error::msg(format!(
                "the download has no {program}"
            )));
        }
    }
    for program in PROGRAMS {
        std::fs::rename(staging.path().join(program), folder.join(program))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(is_newer("0.2.0", "0.1.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("1.0.0", "0.99.0"));
        assert!(!is_newer("0.1.1", "0.1.1"));
        assert!(!is_newer("0.1.0", "0.1.1"));
    }

    #[test]
    fn downloads_are_checked_against_their_sum() {
        let bytes = b"release";
        let hash = sha256(bytes);
        let sums = format!("{hash}  agent-hub-linux-amd64.tar.gz\nabc  other.tar.gz\n");
        assert!(verify(bytes, &sums, "agent-hub-linux-amd64.tar.gz").is_ok());
        assert!(verify(b"changed", &sums, "agent-hub-linux-amd64.tar.gz").is_err());
        assert!(verify(bytes, &sums, "agent-hub-linux-arm64.tar.gz").is_err());
    }

    #[test]
    fn both_programs_are_replaced_in_place() {
        let source = tempfile::tempdir().unwrap();
        for program in PROGRAMS {
            std::fs::write(source.path().join(program), format!("new {program}")).unwrap();
        }
        let archive = source.path().join("release.tar.gz");
        let packed = std::process::Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(source.path())
            .args(PROGRAMS)
            .status()
            .unwrap();
        assert!(packed.success());

        let installed = tempfile::tempdir().unwrap();
        for program in PROGRAMS {
            std::fs::write(installed.path().join(program), "old").unwrap();
        }
        install(&std::fs::read(&archive).unwrap(), installed.path()).unwrap();
        for program in PROGRAMS {
            let contents = std::fs::read_to_string(installed.path().join(program)).unwrap();
            assert_eq!(contents, format!("new {program}"));
        }
        let left: Vec<_> = std::fs::read_dir(installed.path()).unwrap().collect();
        assert_eq!(left.len(), PROGRAMS.len(), "the staging folder is removed");
    }
}
