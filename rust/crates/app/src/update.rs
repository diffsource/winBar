//! Release updater: the latest stable GitHub
//! release, asset `TaskbarTweaker.zip` with exactly `TaskbarTweaker.exe` and `TaskbarTap.dll`,
//! GitHub's SHA-256 digest, and an exe whose FileVersion is the tag. A verified release is staged
//! in `%AppData%\TaskbarTweaker\updates` and takes over on the next launch; portable installs stay
//! in place. The staging folder can also contain an update downloaded by a legacy build.

use crate::net;
use crate::settings::{self, Store};
use crate::{Language, SHELL};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const API: &str = "https://api.github.com/repos/diffsource/winBar/releases/latest";
const DOWNLOAD_PREFIX: &str = "/diffsource/winBar/releases/download/";
const MAX_DOWNLOAD: u64 = 100 * 1024 * 1024;
const MAX_ENTRY: u64 = 50 * 1024 * 1024;
const FILES: [&str; 2] = ["TaskbarTweaker.exe", "TaskbarTap.dll"];
/// Posted to winBar's window: wParam 2 for a new status line, otherwise the end of a check with
/// 1 when an update is staged. lParam 1 for a check the user asked for.
pub const WM_UPDATE: u32 = 0x8000 + 47;

static STATUS: Mutex<(Language, String)> = Mutex::new((Language::English, String::new()));
static BUSY: AtomicBool = AtomicBool::new(false);

pub fn status(lang: Language) -> String {
    STATUS
        .lock()
        .map(|s| {
            if s.0 == lang {
                s.1.clone()
            } else {
                String::new()
            }
        })
        .unwrap_or_default()
}

fn report(lang: Language, text: String) {
    if let Ok(mut status) = STATUS.lock() {
        *status = (lang, text);
    }
    notify(2, 0);
}

/// Tells winBar's window (main thread) about a new status (2), or the end of a check (0 or 1).
fn notify(what: usize, manual: isize) {
    let shell = SHELL.load(Ordering::Acquire);
    if !shell.is_null() {
        let _ = unsafe { crate::bindings::PostMessageW(shell, WM_UPDATE, what, manual) };
    }
}

pub fn current() -> (u32, u32, u32) {
    net::parse_version(env!("CARGO_PKG_VERSION")).unwrap_or((1, 0, 0))
}

fn root() -> PathBuf {
    Store::default_path()
        .parent()
        .map(|dir| dir.join("updates"))
        .unwrap_or_default()
}

fn label(v: (u32, u32, u32)) -> String {
    format!("v{}.{}.{}", v.0, v.1, v.2)
}

/// `ready.json`: version and folder, both checked against their exact shapes.
fn read_ready() -> Option<((u32, u32, u32), String)> {
    let text = std::fs::read_to_string(root().join("ready.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let version = value.get("Version")?.as_str()?;
    let folder = value.get("Folder")?.as_str()?;
    let parsed = net::parse_version(version)?;
    let (prefix, key) = folder.split_once('-')?;
    let valid = net::parse_version(prefix).is_some()
        && prefix.starts_with('v')
        && key.len() == 32
        && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    valid.then(|| (parsed, folder.to_string()))
}

/// Both files of a staged copy are there and the exe carries the staged version. Antivirus or
/// a cleanup tool may remove one of them after staging.
fn staged_ok(version: (u32, u32, u32), folder: &str) -> bool {
    let directory = root().join(folder);
    let exe = directory.join(FILES[0]);
    directory.join(FILES[1]).is_file() && exe.is_file() && matches_version(&exe, version)
}

/// The staged update when one is ready and newer than this build.
pub fn ready() -> Option<String> {
    read_ready()
        .filter(|(v, folder)| *v > current() && staged_ok(*v, folder))
        .map(|(v, _)| label(v))
}

pub fn discard_ready() {
    let _ = std::fs::remove_file(root().join("ready.json"));
}

fn matches_version(exe: &Path, v: (u32, u32, u32)) -> bool {
    net::file_version(exe) == Some([v.0, v.1, v.2, 0])
}

/// `LaunchStagedUpdate`: starts the staged, newer copy instead of this one. `--exit` and
/// `--workspace` never start a second winBar.
pub fn launch_staged(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--exit") || has("--workspace") {
        return false;
    }
    let Some((version, folder)) = read_ready() else {
        return false;
    };
    if version <= current() || !staged_ok(version, &folder) {
        return false;
    }
    let directory = root().join(folder);
    let exe = directory.join(FILES[0]);
    let argument = if has("--folders") {
        "--folders"
    } else if has("--tray") {
        "--tray"
    } else {
        "--updated"
    };
    std::process::Command::new(&exe)
        .arg(argument)
        .current_dir(&directory)
        .spawn()
        .is_ok()
}

/// Checks in the background; a second request while one runs is ignored.
pub fn check(manual: bool, lang: Language) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        let result = check_now(lang);
        let staged = matches!(result, Ok(true));
        if let Err(error) = result {
            report(
                lang,
                if manual {
                    crate::pages::text_dynamic(
                        lang,
                        &format!("Update check failed: {error}"),
                        &format!("Update-Prüfung fehlgeschlagen: {error}"),
                        &format!("Update-Prüefig het nöd klappt: {error}"),
                        &format!("检查更新失败：{}", crate::zh_cn::error(&error)),
                    )
                } else {
                    crate::pages::text(
                        lang,
                        "Could not check for updates. Try again later.",
                        "Update-Prüfung nicht möglich. Später erneut.",
                        "Update-Prüefig nöd möglich. Spöter nomal.",
                    )
                },
            );
        }
        BUSY.store(false, Ordering::Release);
        notify(usize::from(staged), isize::from(manual));
    });
}

/// One check. Ok(true) when an update waits in the staging folder.
fn check_now(lang: Language) -> Result<bool, String> {
    let t = |en: &str, de: &str, ch: &str| crate::pages::text(lang, en, de, ch);
    report(
        lang,
        t(
            "Checking GitHub releases…",
            "Suche nach GitHub-Releases…",
            "Sueche nach GitHub-Releases…",
        ),
    );
    let release = net::get_json(API, 1024 * 1024)?;
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let version = net::parse_version(tag).ok_or("Invalid release version.")?;
    let draft = release["draft"].as_bool().ok_or("Invalid release.")?;
    let prerelease = release["prerelease"].as_bool().ok_or("Invalid release.")?;
    if draft || prerelease || version <= current() {
        let now = label(current());
        report(
            lang,
            crate::pages::text_dynamic(
                lang,
                &format!("Up to date · {now}"),
                &format!("Aktuell · {now}"),
                &format!("Aktuell · {now}"),
                &format!("已是最新版本 · {now}"),
            ),
        );
        return Ok(false);
    }
    if let Some((staged, folder)) = read_ready()
        && staged >= version
    {
        if staged_ok(staged, &folder) {
            let name = label(staged);
            report(
                lang,
                crate::pages::text_dynamic(
                    lang,
                    &format!("Update {name} is ready."),
                    &format!("Update {name} ist bereit."),
                    &format!("Update {name} isch parat."),
                    &format!("更新 {name} 已准备就绪。"),
                ),
            );
            return Ok(true);
        }
        // Damaged since staging: forget it and download again below.
        discard_ready();
    }
    let asset = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|a| a["name"].as_str() == Some("TaskbarTweaker.zip"))
        })
        .ok_or("Release ZIP is missing.")?;
    let url = asset["browser_download_url"].as_str().unwrap_or_default();
    let digest = asset["digest"].as_str().and_then(net::parse_digest);
    let trusted = net::split_https(url)
        .is_some_and(|(host, path)| host == "github.com" && path.starts_with(DOWNLOAD_PREFIX));
    let (true, Some(digest)) = (trusted, digest) else {
        return Err("Release asset cannot be verified.".into());
    };
    let name = label(version);
    report(
        lang,
        crate::pages::text_dynamic(
            lang,
            &format!("Downloading {name} in the background…"),
            &format!("Lade {name} im Hintergrund…"),
            &format!("Lad {name} im Hintergrund…"),
            &format!("正在后台下载 {name}…"),
        ),
    );
    let folder = format!("{name}-{}", settings::guid_key(&settings::new_guid()));
    let directory = root().join(&folder);
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let staged = stage(url, &digest, &directory, version);
    if staged.is_err() {
        let _ = std::fs::remove_dir_all(&directory);
    }
    staged?;
    let marker = root().join("ready.tmp");
    let ready = serde_json::json!({ "Version": name, "Folder": folder });
    std::fs::write(&marker, ready.to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&marker, root().join("ready.json")).map_err(|e| e.to_string())?;
    report(
        lang,
        crate::pages::text_dynamic(
            lang,
            &format!("Update {name} is ready."),
            &format!("Update {name} ist bereit."),
            &format!("Update {name} isch parat."),
            &format!("更新 {name} 已准备就绪。"),
        ),
    );
    Ok(true)
}

/// Download, digest, archive contents, extraction and exe version, in that order.
fn stage(
    url: &str,
    digest: &[u8; 32],
    directory: &Path,
    version: (u32, u32, u32),
) -> Result<(), String> {
    let zip_path = directory.join("release.zip");
    let mut zip = Vec::new();
    let mut hash = net::Sha256::new().ok_or("SHA-256 is not available.")?;
    net::get(url, "application/octet-stream", |part, length| {
        if length.unwrap_or(0) > MAX_DOWNLOAD || (zip.len() + part.len()) as u64 > MAX_DOWNLOAD {
            return Err("Release ZIP is too large.".into());
        }
        hash.update(part);
        zip.extend_from_slice(part);
        Ok(())
    })?;
    let actual = hash.finish().ok_or("SHA-256 failed.")?;
    if !net::same_hash(&actual, digest) {
        return Err("Release checksum does not match GitHub.".into());
    }
    let sizes = zip_entries(&zip).ok_or("Release ZIP has unexpected files.")?;
    std::fs::write(&zip_path, &zip).map_err(|e| e.to_string())?;
    extract(&zip_path, directory)?;
    let _ = std::fs::remove_file(&zip_path);
    for (file, size) in FILES.iter().zip(sizes) {
        let written = std::fs::metadata(directory.join(file)).map(|m| m.len());
        if written.ok() != Some(size) {
            return Err("Release ZIP could not be unpacked.".into());
        }
    }
    if !matches_version(&directory.join(FILES[0]), version) {
        return Err("Release version does not match its executable.".into());
    }
    Ok(())
}

/// Reads the ZIP central directory: exactly the two expected top-level files, each 1 byte to
/// 50 MB. Returns their uncompressed sizes in `FILES` order.
fn zip_entries(zip: &[u8]) -> Option<[u64; 2]> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(zip.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(zip.get(at..at + 4)?.try_into().ok()?));
    let search_from = zip.len().saturating_sub(22 + 65_535);
    let end = (search_from..=zip.len().checked_sub(22)?)
        .rev()
        .find(|&at| u32_at(at) == Some(0x0605_4B50))?;
    if u16_at(end + 10)? != 2 {
        return None;
    }
    let mut at = u32_at(end + 16)? as usize;
    let mut sizes = [0u64; 2];
    let mut seen = [false; 2];
    for _ in 0..2 {
        if u32_at(at)? != 0x0201_4B50 {
            return None;
        }
        let size = u64::from(u32_at(at + 24)?);
        let (name_length, extra, comment) = (
            u16_at(at + 28)? as usize,
            u16_at(at + 30)? as usize,
            u16_at(at + 32)? as usize,
        );
        let name = std::str::from_utf8(zip.get(at + 46..at + 46 + name_length)?).ok()?;
        let index = FILES.iter().position(|f| *f == name)?;
        if seen[index] || size == 0 || size > MAX_ENTRY {
            return None;
        }
        seen[index] = true;
        sizes[index] = size;
        at += 46 + name_length + extra + comment;
    }
    Some(sizes)
}

/// Unpacks with Windows' own `tar.exe` (bsdtar reads ZIP). Entry names were checked before.
fn extract(zip: &Path, directory: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let status = std::process::Command::new(format!(r"{windows}\System32\tar.exe"))
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(directory)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Release ZIP could not be unpacked.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored (uncompressed) ZIP with the given files, as `Compress-Archive` would list them.
    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in files {
            let offset = out.len() as u32;
            let header = |signature: u32, central: bool| {
                let mut h = signature.to_le_bytes().to_vec();
                if central {
                    h.extend([20, 0]);
                }
                h.extend([20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
                h.extend((data.len() as u32).to_le_bytes());
                h.extend((data.len() as u32).to_le_bytes());
                h.extend((name.len() as u16).to_le_bytes());
                h.extend([0, 0]);
                if central {
                    h.extend([0u8; 10]);
                    h.extend(offset.to_le_bytes());
                }
                h.extend(name.as_bytes());
                h
            };
            out.extend(header(0x0403_4B50, false));
            out.extend(*data);
            central.extend(header(0x0201_4B50, true));
        }
        let start = out.len() as u32;
        let count = files.len() as u16;
        out.extend(&central);
        out.extend(0x0605_4B50u32.to_le_bytes());
        out.extend([0, 0, 0, 0]);
        out.extend(count.to_le_bytes());
        out.extend(count.to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(start.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    #[test]
    fn release_zips_hold_exactly_the_two_files() {
        let good = zip(&[("TaskbarTap.dll", b"dll"), ("TaskbarTweaker.exe", b"exe!")]);
        assert_eq!(zip_entries(&good), Some([4, 3]));
        for bad in [
            zip(&[("TaskbarTweaker.exe", b"exe")]),
            zip(&[
                ("TaskbarTweaker.exe", b"exe"),
                ("TaskbarTweaker.exe", b"exe"),
            ]),
            zip(&[
                ("TaskbarTweaker.exe", b"exe"),
                ("..\\TaskbarTap.dll", b"dll"),
            ]),
            zip(&[("TaskbarTweaker.exe", b"exe"), ("TaskbarTap.dll", b"")]),
            zip(&[
                ("TaskbarTweaker.exe", b"exe"),
                ("TaskbarTap.dll", b"dll"),
                ("x.txt", b"x"),
            ]),
        ] {
            assert_eq!(zip_entries(&bad), None);
        }
        assert_eq!(zip_entries(b"not a zip"), None);
    }

    /// Network: stages the real latest release into a temp folder (never `ready.json`).
    /// Run with `cargo test -p app -- --ignored`.
    #[test]
    #[ignore]
    fn stages_the_latest_github_release() {
        let release = net::get_json(API, 1024 * 1024).unwrap();
        let version = net::parse_version(release["tag_name"].as_str().unwrap()).unwrap();
        let asset = release["assets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"].as_str() == Some("TaskbarTweaker.zip"))
            .unwrap();
        let digest = net::parse_digest(asset["digest"].as_str().unwrap()).unwrap();
        let url = asset["browser_download_url"].as_str().unwrap();
        let directory = std::env::temp_dir().join(format!("winbar-stage-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let result = stage(url, &digest, &directory, version);
        let files = FILES.map(|f| directory.join(f).is_file());
        let _ = std::fs::remove_dir_all(&directory);
        result.unwrap();
        assert_eq!(files, [true, true]);
    }
}
