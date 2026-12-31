//! `porthog upgrade` puts the newest version in place of this one. This is the
//! only thing in Porthog that asks the website anything, and only the person
//! who runs the command starts it.
//!
//! It works as the install scripts do: the system's own `curl` and `tar` fetch
//! and unpack the download, and its checksum has to match. The installed program
//! stays as it is until the new one has shown that it runs.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::arguments::DEFAULT_PORT;
use crate::server;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const PROGRAM: &str = if cfg!(windows) {
    "porthog.exe"
} else {
    "porthog"
};

/// Prints what it does, and returns why it could not.
pub fn run() -> Result<(), String> {
    // The install scripts read the same variable.
    let site = std::env::var("PORTHOG_SITE").unwrap_or("https://porthog.dev".into());
    let answer = fetch(&format!("{site}/download/version.txt"))?;
    let newest = String::from_utf8_lossy(&answer).trim().to_string();
    let Some(numbers) = version(&newest) else {
        return Err(format!("{site} did not say which version is the newest."));
    };
    if Some(numbers) == version(CURRENT) {
        println!("Porthog {CURRENT} is the newest version.");
        return Ok(());
    }
    if Some(numbers) < version(CURRENT) {
        println!("You have Porthog {CURRENT}. The newest release is {newest}.");
        return Ok(());
    }

    // The file itself, when a link such as /usr/local/bin/porthog led here.
    let program = std::env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|error| format!("Could not find the installed program: {error}"))?;
    let folder = program.parent().expect("a program is in a folder");
    // Next to the program, because a move is only safe within one disk.
    let new = Temporary(folder.join(format!(
        ".porthog-new-{}{}",
        std::process::id(),
        std::env::consts::EXE_SUFFIX
    )));
    // Says so before the download when this folder is out of reach.
    fs::File::create_new(&new.0).map_err(|error| cannot_write(&program, &error))?;

    println!("Downloading Porthog {newest}");
    let download = download(&site)?;
    let unpacked = unpack(&download)?;
    fs::copy(unpacked.0.join(PROGRAM), &new.0)
        .and_then(|_| keep_access(&program, &new.0))
        .map_err(|error| cannot_write(&program, &error))?;
    check(&new.0, &newest)?;
    replace(&program, &new.0).map_err(|error| cannot_write(&program, &error))?;
    println!(
        "Upgraded Porthog from {CURRENT} to {newest}\nSee what is new: https://porthog.dev/changelog"
    );
    if server::is_running(DEFAULT_PORT) {
        println!("Stop porthog ui and start it again to use the new version there.");
    }
    Ok(())
}

/// A file or folder that goes away again, also after an error.
struct Temporary(PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = if self.0.is_dir() {
            fs::remove_dir_all(&self.0)
        } else {
            fs::remove_file(&self.0)
        };
    }
}

fn version(text: &str) -> Option<[u32; 3]> {
    let numbers: Vec<_> = text
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    numbers.try_into().ok()
}

/// The checksum at the start of a `.sha256` file.
fn checksum(text: &[u8]) -> Option<String> {
    let start = std::str::from_utf8(text.get(..64)?).ok()?;
    start
        .bytes()
        .all(|letter| letter.is_ascii_hexdigit())
        .then(|| start.to_ascii_lowercase())
}

/// Fetches the archive for this system and compares its checksum.
fn download(site: &str) -> Result<Vec<u8>, String> {
    let system = std::env::consts::OS;
    let processor = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    };
    let ending = if cfg!(windows) { "zip" } else { "tar.gz" };
    let url = format!("{site}/download/porthog-{system}-{processor}.{ending}");
    // After a release, a server on the way can still hold the last download.
    // It does not have one under an address with the new checksum. The second
    // try is for a release that goes online at this moment.
    for again in ["", "&again=1"] {
        if !again.is_empty() {
            thread::sleep(Duration::from_secs(2));
        }
        let expected = checksum(&fetch(&format!("{url}.sha256"))?)
            .ok_or(format!("{site} did not say how to check the download."))?;
        let archive = fetch(&format!("{url}?sha256={expected}{again}"))?;
        let actual: String = Sha256::digest(&archive)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if actual == expected {
            return Ok(archive);
        }
    }
    Err("The download does not match its checksum, so it was not installed. Try again in a few minutes.".into())
}

fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let mut command = system_tool("curl");
    // Only the name Porthog, instead of the version of curl.
    command.args(["-fsSL", "--user-agent", "porthog"]);
    command.args(["--connect-timeout", "15", "--speed-time", "30"]);
    if url.starts_with("https:") {
        // Also after a redirect.
        command.args(["--proto", "=https"]);
    }
    let output = command
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| missing("curl", &error))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let said = String::from_utf8_lossy(&output.stderr);
    let said = said.trim();
    Err(match output.status.code() {
        // No such name, no connection, and no answer in time.
        Some(5 | 6 | 7 | 28) => {
            let site = url.split("/download/").next().unwrap_or(url);
            format!("Could not reach {site}. Check your network connection.\n{said}")
        }
        _ => format!("Could not download {url}\n{said}"),
    })
}

/// Unpacks the program into a new folder outside the installed one.
fn unpack(archive: &[u8]) -> Result<Temporary, String> {
    let failed = |why: &str| format!("The download could not be unpacked.\n{why}");
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let name = format!("porthog-{}-{}", std::process::id(), time.as_nanos());
    let path = std::env::temp_dir().join(name);
    // Fails when it exists, so nobody else can have prepared it.
    fs::create_dir(&path).map_err(|error| failed(&error.to_string()))?;
    let folder = Temporary(path);
    fs::write(folder.0.join("archive"), archive).map_err(|error| failed(&error.to_string()))?;
    let output = system_tool("tar")
        // On Windows it is a zip, which the tar of Windows finds out itself.
        .args([
            if cfg!(windows) { "-xf" } else { "-xzf" },
            "archive",
            PROGRAM,
        ])
        .current_dir(&folder.0)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| missing("tar", &error))?;
    if !output.status.success() {
        return Err(failed(String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(folder)
}

/// Windows 10 and later have both tools. Another one in `Path`, such as the
/// one of Git, may not read a zip.
fn system_tool(name: &str) -> Command {
    match std::env::var_os("SystemRoot") {
        Some(root) if cfg!(windows) => Command::new(
            PathBuf::from(root)
                .join("System32")
                .join(format!("{name}.exe")),
        ),
        _ => Command::new(name),
    }
}

fn missing(tool: &str, error: &io::Error) -> String {
    if error.kind() == io::ErrorKind::NotFound {
        format!("porthog upgrade needs {tool}, and this system does not have it.")
    } else {
        format!("Could not start {tool}: {error}")
    }
}

/// The new file gets the permissions and the owner of the installed one, also
/// when `sudo` runs this.
fn keep_access(program: &Path, new: &Path) -> io::Result<()> {
    let old = fs::metadata(program)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, chown};
        let now = fs::metadata(new)?;
        if (now.uid(), now.gid()) != (old.uid(), old.gid()) {
            // Only an administrator may give a file away.
            let _ = chown(new, Some(old.uid()), Some(old.gid()));
        }
    }
    fs::OpenOptions::new().append(true).open(new)?.sync_all()?;
    fs::set_permissions(new, old.permissions())
}

/// Runs the new program once. A wrong or broken one must not be installed.
fn check(new: &Path, wanted: &str) -> Result<(), String> {
    let output = Command::new(new)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("Porthog {wanted} does not start on this system: {error}"))?;
    if String::from_utf8_lossy(&output.stdout).trim() == format!("porthog {wanted}") {
        Ok(())
    } else {
        Err(format!(
            "The download is not version {wanted}, so it was not installed. Try again in a few minutes."
        ))
    }
}

/// Moves the new program into place. When that fails, the old one is still there.
#[cfg(not(windows))]
fn replace(program: &Path, new: &Path) -> io::Result<()> {
    // One step, and safe while an old copy still runs.
    fs::rename(new, program)
}

/// Windows does not replace a program that runs, but it does rename it.
#[cfg(windows)]
fn replace(program: &Path, new: &Path) -> io::Result<()> {
    let old = old_copy(program);
    if old.exists() {
        fs::remove_file(&old).map_err(|_| {
            io::Error::other("an older Porthog still runs. Stop it, and run this again.")
        })?;
    }
    fs::rename(program, &old)?;
    // A virus scanner can hold a new file for a moment.
    let mut moved = fs::rename(new, program);
    for _ in 0..20 {
        if moved.is_ok() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
        moved = fs::rename(new, program);
    }
    if moved.is_err() {
        fs::rename(&old, program)?;
    }
    moved
}

/// `install.ps1` uses the same name.
#[cfg(windows)]
fn old_copy(program: &Path) -> PathBuf {
    program.with_extension("exe.old")
}

/// Removes the copy that ran during the last upgrade.
#[cfg(windows)]
pub fn remove_old_copy() {
    if let Ok(program) = std::env::current_exe() {
        let _ = fs::remove_file(old_copy(&program));
    }
}

fn cannot_write(program: &Path, error: &io::Error) -> String {
    let folder = program.parent().unwrap_or(program).display();
    if error.kind() != io::ErrorKind::PermissionDenied {
        return format!("Could not put the new version in {folder}: {error}");
    }
    let how = if cfg!(windows) {
        "Open a terminal as administrator and run porthog upgrade there.".to_string()
    } else {
        format!("Run: sudo \"{}\" upgrade", program.display())
    };
    format!("You do not have permission to change {folder}.\n{how}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(version("0.10.0") > version("0.9.12"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version(CURRENT).is_some());
        for text in ["", "1.2", "1.2.3.4", "v1.2.3", "1.2.x", "<!doctype html>"] {
            assert_eq!(version(text), None, "{text}");
        }
    }

    #[test]
    fn reads_only_a_real_checksum() {
        let sum = "AB".repeat(32);
        let file = format!("{sum}  porthog-linux-arm64.tar.gz\n");
        assert_eq!(checksum(file.as_bytes()), Some("ab".repeat(32)));
        assert_eq!(checksum(b"abc"), None);
        assert_eq!(checksum("<!doctype html>".repeat(9).as_bytes()), None);
    }

    #[test]
    fn keeps_the_program_when_the_new_one_cannot_move() {
        let name = format!("porthog-replace-{}", std::process::id());
        let folder = Temporary(std::env::temp_dir().join(name));
        fs::create_dir(&folder.0).unwrap();
        let (program, new) = (folder.0.join(PROGRAM), folder.0.join("new"));
        fs::write(&program, "old").unwrap();
        assert!(replace(&program, &new).is_err());
        assert_eq!(fs::read(&program).unwrap(), b"old");
        fs::write(&new, "new").unwrap();
        replace(&program, &new).unwrap();
        assert_eq!(fs::read(&program).unwrap(), b"new");
    }
}
