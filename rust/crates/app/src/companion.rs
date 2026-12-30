//! Optional companion apps. Holm Local (https://github.com/mschr703/Holm, Apache-2.0) is a
//! separate fork of ademerci's Holm; Spotlite (https://github.com/diffsource/spotlite) is a separate
//! app from the winBar team. Only when the user asks, winBar downloads the app's Windows build from
//! its latest stable GitHub release, checks GitHub's SHA-256 digest, the product name and the
//! release version, installs it per user and starts it. winBar never downloads anything for them on
//! its own; both companions can be updated from winBar on request.

use crate::bindings::*;
use crate::{Language, SHELL, net, win};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_core::{Interface, PCWSTR};

pub struct Companion {
    /// Index into `ALL`, sent as lParam of `WM_COMPANION`.
    pub index: usize,
    /// Display name, install folder, Start menu shortcut and installed `<name>.exe`.
    pub name: &'static str,
    /// Windows FileVersionInfo.ProductName of the expected release binary.
    expected_product: &'static str,
    /// Exact release asset to verify; Holm ships its binary and notices together.
    release_asset: &'static str,
    pub repository: &'static str,
    api: &'static str,
    /// Lowercase path every download URL must start with.
    download_prefix: &'static str,
    /// The app updates itself once installed; otherwise winBar offers its own update button.
    pub self_updating: bool,
}

pub static HOLM: Companion = Companion {
    index: 0,
    name: "Holm",
    expected_product: "Holm Local",
    release_asset: "Holm-win-x64.zip",
    repository: "https://github.com/mschr703/Holm",
    api: "https://api.github.com/repos/mschr703/Holm/releases/latest",
    download_prefix: "/mschr703/holm/releases/download/",
    self_updating: false,
};

pub static SPOTLITE: Companion = Companion {
    index: 1,
    name: "Spotlite",
    expected_product: "Spotlite",
    release_asset: "Spotlite.exe",
    repository: "https://github.com/diffsource/spotlite",
    api: "https://api.github.com/repos/diffsource/spotlite/releases/latest",
    download_prefix: "/diffsource/spotlite/releases/download/",
    self_updating: false,
};

pub static ALL: [&Companion; 2] = [&HOLM, &SPOTLITE];

const MAX_DOWNLOAD: u64 = 400 * 1024 * 1024;
/// Posted to winBar's window: wParam 0 for a new status line, 1 when a release waits for the
/// user's yes, 2 when the app was installed; lParam is the companion's index.
pub const WM_COMPANION: u32 = 0x8000 + 48;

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

struct Slot {
    status: Mutex<(Language, String)>,
    pending: Mutex<Option<Release>>,
    busy: AtomicBool,
}

static SLOTS: [Slot; 2] = [const {
    Slot {
        status: Mutex::new((Language::English, String::new())),
        pending: Mutex::new(None),
        busy: AtomicBool::new(false),
    }
}; 2];

impl Companion {
    fn trusted_download(&self, url: &str, tag: &str) -> bool {
        net::split_https(url).is_some_and(|(host, path)| {
            host == "github.com"
                && path.to_ascii_lowercase()
                    == format!(
                        "{}{}/{}",
                        self.download_prefix,
                        tag.to_ascii_lowercase(),
                        self.release_asset.to_ascii_lowercase()
                    )
        })
    }

    fn slot(&self) -> &'static Slot {
        &SLOTS[self.index]
    }

    fn asset(&self) -> String {
        format!("{}.exe", self.name)
    }

    pub fn release_asset(&self) -> &'static str {
        self.release_asset
    }

    pub fn status(&self, lang: Language) -> String {
        self.slot()
            .status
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

    pub fn set_status(&self, lang: Language, text: String) {
        if let Ok(mut status) = self.slot().status.lock() {
            *status = (lang, text);
        }
        self.notify(0);
    }

    pub fn busy(&self) -> bool {
        self.slot().busy.load(Ordering::Acquire)
    }

    fn notify(&self, what: usize) {
        let shell = SHELL.load(Ordering::Acquire);
        if !shell.is_null() {
            let _ = unsafe { PostMessageW(shell, WM_COMPANION, what, self.index as isize) };
        }
    }

    pub fn install_directory(&self) -> PathBuf {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("Programs")
            .join(self.name)
    }

    pub fn exe_path(&self) -> PathBuf {
        self.install_directory().join(self.asset())
    }

    pub fn is_installed(&self) -> bool {
        self.exe_path().is_file()
    }

    /// Process ids of every copy of the app, including a Microsoft Store or manually extracted one.
    fn processes(&self) -> Vec<u32> {
        let asset = self.asset();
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
                if win::from_wide(&entry.szExeFile).eq_ignore_ascii_case(&asset) {
                    pids.push(entry.th32ProcessID);
                }
                ok = Process32NextW(snapshot, &mut entry).as_bool();
            }
            let _ = CloseHandle(snapshot);
        }
        pids
    }

    pub fn any_running(&self) -> bool {
        !self.processes().is_empty()
    }

    /// The copy winBar installed is running (its exe is locked then).
    fn installed_running(&self) -> bool {
        let exe = self.exe_path().display().to_string();
        self.processes()
            .into_iter()
            .filter_map(win::process_path)
            .any(|path| path.eq_ignore_ascii_case(&exe))
    }

    pub fn launch(&self) -> bool {
        let (verb, exe, dir) = (
            win::wide("open"),
            win::wide(&self.exe_path().display().to_string()),
            win::wide(&self.install_directory().display().to_string()),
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

    /// Looks up the latest stable release on a worker thread, then asks the main thread
    /// (WM_COMPANION 1).
    pub fn find_latest(&'static self, lang: Language) {
        if self.slot().busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let name = self.name;
        self.set_status(
            lang,
            crate::pages::text_dynamic(
                lang,
                &format!("Checking {name}'s latest release…"),
                &format!("Suche das neueste {name}-Release…"),
                &format!("Sueche s neuschte {name}-Release…"),
                &format!("正在检查 {name} 的最新版本…"),
            ),
        );
        std::thread::spawn(move || {
            match self.latest() {
                Ok(release) => {
                    if let Ok(mut pending) = self.slot().pending.lock() {
                        *pending = Some(release);
                    }
                    self.slot().busy.store(false, Ordering::Release);
                    self.notify(1);
                    return;
                }
                Err(error) => self.failed(lang, &error),
            }
            self.slot().busy.store(false, Ordering::Release);
        });
    }

    fn failed(&self, lang: Language, error: &str) {
        if self.name == "Holm" && error == "HTTP 404" {
            self.set_status(
                lang,
                crate::pages::text_dynamic(
                    lang,
                    "Holm Local has no stable release available yet.",
                    "Für Holm Local ist noch kein stabiles Release verfügbar.",
                    "Für Holm Local isch no kei stabils Release verfügbar.",
                    "Holm Local 暂无可用的稳定版本。",
                ),
            );
            return;
        }
        let name = self.name;
        self.set_status(
            lang,
            crate::pages::text_dynamic(
                lang,
                &format!("{name} could not be installed: {error}"),
                &format!("{name} konnte nicht installiert werden: {error}"),
                &format!("{name} het nöd chöne installiert wärde: {error}"),
                &format!("无法安装 {name}：{}", crate::zh_cn::error(error)),
            ),
        );
    }

    /// The release found by `find_latest`, once.
    pub fn take_pending(&self) -> Option<Release> {
        self.slot().pending.lock().ok()?.take()
    }

    fn latest(&self) -> Result<Release, String> {
        let release = net::get_json(self.api, 1024 * 1024)?;
        let tag = release["tag_name"].as_str().unwrap_or_default();
        let version = net::parse_version(tag).ok_or("The latest release has no valid version.")?;
        if release["draft"].as_bool() != Some(false)
            || release["prerelease"].as_bool() != Some(false)
        {
            return Err("The latest release is not a stable release.".into());
        }
        let wanted = self.release_asset();
        let asset = release["assets"]
            .as_array()
            .and_then(|a| {
                a.iter()
                    .find(|a| a["name"].as_str() == Some(wanted))
            })
            .ok_or("The release has no Windows download.")?;
        let url = asset["browser_download_url"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let trusted = self.trusted_download(&url, tag);
        let digest = asset["digest"].as_str().and_then(net::parse_digest);
        let (true, Some(sha256)) = (trusted, digest) else {
            return Err("The download cannot be verified.".into());
        };
        let size = asset["size"].as_u64();
        if size.unwrap_or(0) > MAX_DOWNLOAD {
            return Err("The download is unexpectedly large.".into());
        }
        Ok(Release {
            version,
            url,
            sha256,
            size,
        })
    }

    /// Installs on a worker thread with progress in the status line; WM_COMPANION 2 on success.
    pub fn install(&'static self, release: Release, lang: Language) {
        if self.slot().busy.swap(true, Ordering::AcqRel) {
            return;
        }
        std::thread::spawn(move || {
            let _ = unsafe { CoInitializeEx(core::ptr::null_mut(), 2) }; // for the Start menu shortcut
            match self.download(&release, lang) {
                Ok(()) => {
                    self.create_shortcut();
                    self.slot().busy.store(false, Ordering::Release);
                    self.notify(2);
                    return;
                }
                Err(error) => self.failed(lang, &error),
            }
            self.slot().busy.store(false, Ordering::Release);
        });
    }

    fn download(&self, release: &Release, lang: Language) -> Result<(), String> {
        if self.index == HOLM.index {
            self.download_holm_package(release, lang)
        } else {
            self.download_executable(release, lang)
        }
    }

    fn download_verified(
        &self,
        release: &Release,
        lang: Language,
        temp: &std::path::Path,
    ) -> Result<(), String> {
        use std::io::Write;
        let name = self.name;
        let mut file = std::fs::File::create_new(temp).map_err(|e| e.to_string())?;
        let mut hash = net::Sha256::new().ok_or("SHA-256 is not available.")?;
        let mut total = 0u64;
        let mut last = -2i64;
        net::get(&release.url, "application/octet-stream", |part, length| {
            let expected = length.or(release.size);
            total = total
                .checked_add(part.len() as u64)
                .ok_or("The download is unexpectedly large.")?;
            if expected.unwrap_or(0) > MAX_DOWNLOAD || total > MAX_DOWNLOAD {
                return Err("The download is unexpectedly large.".into());
            }
            if !hash.update(part) {
                return Err("SHA-256 failed.".into());
            }
            file.write_all(part).map_err(|e| e.to_string())?;
            let percent = expected
                .filter(|&e| e > 0)
                .map_or(-1, |e| (total * 100 / e).min(100) as i64);
            if percent != last {
                last = percent;
                self.set_status(
                    lang,
                    if percent < 0 {
                        crate::pages::text_dynamic(
                            lang,
                            &format!("Downloading {name}…"),
                            &format!("Lade {name}…"),
                            &format!("Lad {name}…"),
                            &format!("正在下载 {name}……"),
                        )
                    } else {
                        crate::pages::text_dynamic(
                            lang,
                            &format!("Downloading {name}… {percent} %"),
                            &format!("Lade {name}… {percent} %"),
                            &format!("Lad {name}… {percent} %"),
                            &format!("正在下载 {name}… {percent}%"),
                        )
                    },
                );
            }
            Ok(())
        })?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        let actual = hash.finish().ok_or("SHA-256 failed.")?;
        if net::same_hash(&actual, &release.sha256) {
            Ok(())
        } else {
            Err("The download does not match GitHub's checksum.".into())
        }
    }

    fn verify_executable(
        &self,
        exe: &std::path::Path,
        version: (u32, u32, u32),
    ) -> Result<(), String> {
        if net::product_name(exe).as_deref() == Some(self.expected_product)
            && net::file_version(exe) == Some([version.0, version.1, version.2, 0])
        {
            Ok(())
        } else {
            Err("The downloaded file is not the expected version.".into())
        }
    }

    fn download_executable(&self, release: &Release, lang: Language) -> Result<(), String> {
        let directory = self.install_directory();
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let temp = directory.join(format!(
            "{}.{}.download",
            self.name,
            crate::settings::guid_key(&crate::settings::new_guid())
        ));
        let result = (|| {
            self.download_verified(release, lang, &temp)?;
            self.verify_executable(&temp, release.version)?;
            if std::fs::rename(&temp, self.exe_path()).is_err() {
                return Err(if self.installed_running() {
                    "The app is running. Quit it and try again.".to_string()
                } else {
                    "The app could not be moved into place.".to_string()
                });
            }
            self.mark_as_downloaded(&release.url);
            Ok(())
        })();
        let _ = std::fs::remove_file(&temp);
        result
    }

    fn download_holm_package(&self, release: &Release, lang: Language) -> Result<(), String> {
        let directory = self.install_directory();
        let parent = directory.parent().ok_or("No install directory is available.")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let token = crate::settings::guid_key(&crate::settings::new_guid());
        let stage = parent.join(format!(".Holm-{token}.staging"));
        let previous = parent.join(format!(".Holm-{token}.previous"));
        std::fs::create_dir(&stage).map_err(|e| e.to_string())?;
        let zip = stage.join("package.zip");
        let content = stage.join("content");
        let result = (|| {
            self.download_verified(release, lang, &zip)?;
            crate::holm_package::unpack(&zip, &content)?;
            self.verify_executable(&content.join(self.asset()), release.version)?;
            if self.installed_running() {
                return Err("The app is running. Quit it and try again.".into());
            }
            let had_previous = directory.exists();
            if had_previous {
                std::fs::rename(&directory, &previous)
                    .map_err(|_| "The app could not be moved into place.")?;
            }
            if std::fs::rename(&content, &directory).is_err() {
                if had_previous && std::fs::rename(&previous, &directory).is_err() {
                    return Err(format!(
                        "The previous Holm installation is still at {}.",
                        previous.display()
                    ));
                }
                return Err("The app could not be moved into place.".into());
            }
            self.mark_as_downloaded(&release.url);
            if had_previous {
                let _ = std::fs::remove_dir_all(&previous);
            }
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&stage);
        result
    }

    /// Mark of the Web, as a browser would set it, so SmartScreen and policies still judge the
    /// downloaded exe.
    fn mark_as_downloaded(&self, source: &str) {
        let stream = format!("{}:Zone.Identifier", self.exe_path().display());
        let _ = std::fs::write(
            stream,
            format!(
                "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl={}\r\nHostUrl={source}\r\n",
                self.repository
            ),
        );
    }

    fn create_shortcut(&self) {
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
        let exe = self.exe_path().display().to_string();
        let link: Option<IShellLinkW> = crate::colors::create(&ShellLink);
        let Some(link) = link else { return };
        let (path, dir, name) = (
            win::wide(&exe),
            win::wide(&self.install_directory().display().to_string()),
            win::wide(self.name),
        );
        let target = win::wide(
            &programs
                .join(format!("{}.lnk", self.name))
                .display()
                .to_string(),
        );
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn companions_only_trust_their_own_release_downloads() {
        for (i, app) in ALL.iter().enumerate() {
            assert_eq!(app.index, i);
            let repo = app.repository.trim_start_matches("https://github.com");
            assert_eq!(
                app.download_prefix,
                format!("{}/releases/download/", repo.to_ascii_lowercase())
            );
            assert!(app.api.ends_with(&format!("/repos{repo}/releases/latest")));
        }
        assert!(HOLM.trusted_download(
            "https://github.com/mschr703/Holm/releases/download/v2.10.2/Holm-win-x64.zip",
            "v2.10.2"
        ));
        assert!(!HOLM.trusted_download(
            "https://github.com/ademerci/Holm/releases/download/v2.10.2/Holm-win-x64.zip",
            "v2.10.2"
        ));
        assert!(!HOLM.trusted_download(
            "https://github.com/diffsource/spotlite/releases/download/v0.2.0/Spotlite.exe",
            "v0.2.0"
        ));
        assert!(!HOLM.trusted_download(
            "https://github.com/mschr703/Holm/releases/download/v2.10.1/Holm-win-x64.zip",
            "v2.10.2"
        ));
        assert!(!HOLM.trusted_download(
            "https://github.com/mschr703/Holm/releases/download/v2.10.2/Holm.exe",
            "v2.10.2"
        ));
        assert_eq!(HOLM.expected_product, "Holm Local");
        assert_eq!(HOLM.release_asset(), "Holm-win-x64.zip");
        assert_eq!(SPOTLITE.release_asset(), "Spotlite.exe");
        assert!(!HOLM.self_updating);
    }

    #[test]
    #[ignore = "network"]
    fn spotlite_latest_release_verifies() {
        let release = SPOTLITE.latest().unwrap();
        assert!(release.version >= (0, 2, 0));
    }
}
