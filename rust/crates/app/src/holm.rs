//! Optional companion app (HolmInstaller.cs). Holm (https://github.com/ademerci/Holm, MIT license)
//! is a separate project by another developer. Only when the user asks, winBar downloads Holm's
//! Windows build from its latest stable GitHub release, checks GitHub's SHA-256 digest, the
//! product name and the release version, installs it per user and starts it. Holm keeps itself up
//! to date after that; winBar never downloads anything for Holm on its own.

use crate::bindings::*;
use crate::{Language, SHELL, net, win};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_core::{Interface, PCWSTR};

pub const REPOSITORY: &str = "https://github.com/ademerci/Holm";
const API: &str = "https://api.github.com/repos/ademerci/Holm/releases/latest";
const DOWNLOAD_PREFIX: &str = "/ademerci/holm/releases/download/";
const ASSET: &str = "Holm.exe";
const MAX_DOWNLOAD: u64 = 400 * 1024 * 1024;
/// Posted to winBar's window: wParam 0 for a new status line, 1 when a release waits for the
/// user's yes, 2 when Holm was installed.
pub const WM_HOLM: u32 = 0x8000 + 48;

#[derive(Clone)]
pub struct Release {
    pub version: (u32, u32, u32),
    url: String,
    sha256: [u8; 32],
    pub size: Option<u64>,
}

impl Release {
    pub fn label(&self) -> String {
        format!("{}.{}.{}", self.version.0, self.version.1, self.version.2)
    }
}

static STATUS: Mutex<(Language, String)> = Mutex::new((Language::English, String::new()));
static PENDING: Mutex<Option<Release>> = Mutex::new(None);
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

pub fn set_status(lang: Language, text: String) {
    if let Ok(mut status) = STATUS.lock() {
        *status = (lang, text);
    }
    notify(0);
}

pub fn busy() -> bool {
    BUSY.load(Ordering::Acquire)
}

fn notify(what: usize) {
    let shell = SHELL.load(Ordering::Acquire);
    if !shell.is_null() {
        let _ = unsafe { PostMessageW(shell, WM_HOLM, what, 0) };
    }
}

pub fn install_directory() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("Programs")
        .join("Holm")
}

pub fn exe_path() -> PathBuf {
    install_directory().join(ASSET)
}

pub fn is_installed() -> bool {
    exe_path().is_file()
}

/// Process ids of every Holm.exe, including a Microsoft Store or manually extracted copy.
fn holm_processes() -> Vec<u32> {
    let mut pids = Vec::new();
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(0x2, 0); // TH32CS_SNAPPROCESS
        if snapshot as isize == -1 {
            return pids;
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snapshot, &mut entry).as_bool();
        while ok {
            if win::from_wide(&entry.szExeFile).eq_ignore_ascii_case(ASSET) {
                pids.push(entry.th32ProcessID);
            }
            ok = Process32NextW(snapshot, &mut entry).as_bool();
        }
        let _ = CloseHandle(snapshot);
    }
    pids
}

pub fn any_running() -> bool {
    !holm_processes().is_empty()
}

/// The copy winBar installed is running (its exe is locked then).
fn installed_running() -> bool {
    let exe = exe_path().display().to_string();
    holm_processes()
        .into_iter()
        .filter_map(win::process_path)
        .any(|path| path.eq_ignore_ascii_case(&exe))
}

pub fn launch() -> bool {
    let (verb, exe, dir) = (
        win::wide("open"),
        win::wide(&exe_path().display().to_string()),
        win::wide(&install_directory().display().to_string()),
    );
    let result = unsafe {
        ShellExecuteW(
            core::ptr::null_mut(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(exe.as_ptr()),
            PCWSTR::null(),
            PCWSTR(dir.as_ptr()),
            1,
        )
    };
    result as isize > 32
}

/// Looks up the latest stable release on a worker thread, then asks the main thread (WM_HOLM 1).
pub fn find_latest(lang: Language) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let t = move |en: &str, de: &str, ch: &str| crate::pages::text(lang, en, de, ch);
    set_status(
        lang,
        t(
            "Checking Holm's latest release…",
            "Suche das neueste Holm-Release…",
            "Sueche s neuschte Holm-Release…",
        ),
    );
    std::thread::spawn(move || {
        match latest() {
            Ok(release) => {
                if let Ok(mut pending) = PENDING.lock() {
                    *pending = Some(release);
                }
                BUSY.store(false, Ordering::Release);
                notify(1);
                return;
            }
            Err(error) => set_status(
                lang,
                crate::pages::text_dynamic(
                    lang,
                    &format!("Holm could not be installed: {error}"),
                    &format!("Holm konnte nicht installiert werden: {error}"),
                    &format!("Holm het nöd chöne installiert wärde: {error}"),
                    &format!("无法安装 Holm：{}", crate::zh_cn::error(&error)),
                ),
            ),
        }
        BUSY.store(false, Ordering::Release);
    });
}

/// The release found by `find_latest`, once.
pub fn take_pending() -> Option<Release> {
    PENDING.lock().ok()?.take()
}

fn latest() -> Result<Release, String> {
    let release = net::get_json(API, 1024 * 1024)?;
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let version = net::parse_version(tag).ok_or("Holm's latest release has no valid version.")?;
    if release["draft"].as_bool() != Some(false) || release["prerelease"].as_bool() != Some(false) {
        return Err("Holm's latest release is not a stable release.".into());
    }
    let asset = release["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"].as_str() == Some(ASSET)))
        .ok_or("Holm's release has no Windows download.")?;
    let url = asset["browser_download_url"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let trusted = net::split_https(&url).is_some_and(|(host, path)| {
        host == "github.com" && path.to_ascii_lowercase().starts_with(DOWNLOAD_PREFIX)
    });
    let digest = asset["digest"].as_str().and_then(net::parse_digest);
    let (true, Some(sha256)) = (trusted, digest) else {
        return Err("Holm's download cannot be verified.".into());
    };
    let size = asset["size"].as_u64();
    if size.unwrap_or(0) > MAX_DOWNLOAD {
        return Err("Holm's download is unexpectedly large.".into());
    }
    Ok(Release {
        version,
        url,
        sha256,
        size,
    })
}

/// Installs on a worker thread with progress in the status line; WM_HOLM 2 on success.
pub fn install(release: Release, lang: Language) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 2) }; // for the Start menu shortcut
        match download(&release, lang) {
            Ok(()) => {
                create_shortcut();
                BUSY.store(false, Ordering::Release);
                notify(2);
                return;
            }
            Err(error) => set_status(
                lang,
                crate::pages::text_dynamic(
                    lang,
                    &format!("Holm could not be installed: {error}"),
                    &format!("Holm konnte nicht installiert werden: {error}"),
                    &format!("Holm het nöd chöne installiert wärde: {error}"),
                    &format!("无法安装 Holm：{}", crate::zh_cn::error(&error)),
                ),
            ),
        }
        BUSY.store(false, Ordering::Release);
    });
}

fn download(release: &Release, lang: Language) -> Result<(), String> {
    use std::io::Write;
    let directory = install_directory();
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let temp = directory.join(format!(
        "Holm.{}.download",
        crate::settings::guid_key(&crate::settings::new_guid())
    ));
    let result = (|| {
        let mut file = std::fs::File::create_new(&temp).map_err(|e| e.to_string())?;
        let mut hash = net::Sha256::new().ok_or("SHA-256 is not available.")?;
        let mut total = 0u64;
        let mut last = -2i64;
        net::get(&release.url, "application/octet-stream", |part, length| {
            let expected = length.or(release.size);
            total += part.len() as u64;
            if expected.unwrap_or(0) > MAX_DOWNLOAD || total > MAX_DOWNLOAD {
                return Err("Holm's download is unexpectedly large.".into());
            }
            hash.update(part);
            file.write_all(part).map_err(|e| e.to_string())?;
            let percent = expected
                .filter(|&e| e > 0)
                .map_or(-1, |e| (total * 100 / e).min(100) as i64);
            if percent != last {
                last = percent;
                set_status(
                    lang,
                    if percent < 0 {
                        crate::pages::text(lang, "Downloading Holm…", "Lade Holm…", "Lad Holm…")
                    } else {
                        crate::pages::text_dynamic(
                            lang,
                            &format!("Downloading Holm… {percent} %"),
                            &format!("Lade Holm… {percent} %"),
                            &format!("Lad Holm… {percent} %"),
                            &format!("正在下载 Holm… {percent}%"),
                        )
                    },
                );
            }
            Ok(())
        })?;
        drop(file);
        let actual = hash.finish().ok_or("SHA-256 failed.")?;
        if !net::same_hash(&actual, &release.sha256) {
            return Err("The download does not match GitHub's checksum.".to_string());
        }
        // Holm's release workflow stamps every exe with ProductName "Holm" and FileVersion x.y.z.0.
        let v = release.version;
        if net::product_name(&temp).as_deref() != Some("Holm")
            || net::file_version(&temp) != Some([v.0, v.1, v.2, 0])
        {
            return Err("The downloaded file is not the expected Holm version.".to_string());
        }
        if std::fs::rename(&temp, exe_path()).is_err() {
            return Err(if installed_running() {
                "Holm is running. Quit Holm and try again.".to_string()
            } else {
                "Holm could not be moved into place.".to_string()
            });
        }
        mark_as_downloaded(&release.url);
        Ok(())
    })();
    let _ = std::fs::remove_file(&temp);
    result
}

/// Mark of the Web, as a browser would set it, so SmartScreen and policies still judge the
/// third-party exe.
fn mark_as_downloaded(source: &str) {
    let stream = format!("{}:Zone.Identifier", exe_path().display());
    let _ = std::fs::write(
        stream,
        format!("[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl={REPOSITORY}\r\nHostUrl={source}\r\n"),
    );
}

fn create_shortcut() {
    let Some(programs) = std::env::var_os("APPDATA").map(|a| {
        PathBuf::from(a)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
    }) else {
        return;
    };
    let _ = std::fs::create_dir_all(&programs);
    let exe = exe_path().display().to_string();
    let link: Option<IShellLinkW> = crate::colors::create(&ShellLink);
    let Some(link) = link else { return };
    let (path, dir, name) = (
        win::wide(&exe),
        win::wide(&install_directory().display().to_string()),
        win::wide("Holm"),
    );
    let target = win::wide(&programs.join("Holm.lnk").display().to_string());
    unsafe {
        let _ = link.SetPath(PCWSTR(path.as_ptr()));
        let _ = link.SetWorkingDirectory(PCWSTR(dir.as_ptr()));
        let _ = link.SetDescription(PCWSTR(name.as_ptr()));
        let _ = link.SetIconLocation(PCWSTR(path.as_ptr()), 0);
        if let Ok(file) = link.cast::<IPersistFile>() {
            let _ = file.Save(Some(target.as_ptr()), true);
        }
    }
}
