//! HTTPS downloads through WinHTTP, SHA-256 through CNG and file version info: what the updater
//! and the companion installer need, without an HTTP or crypto crate. Everything here blocks, so it
//! runs on worker threads only.

use crate::bindings::*;
use crate::win;
use windows_core::PCWSTR;

const USER_AGENT: &str = "winBar/1.0 (+https://github.com/diffsource/winBar)";

struct Handle(HINTERNET);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn open(handle: HINTERNET, what: &str) -> Result<Handle, String> {
    if handle.is_null() {
        Err(format!("{what} failed ({})", unsafe { GetLastError() }))
    } else {
        Ok(Handle(handle))
    }
}

/// Splits `https://host/path` into host and path. Anything but HTTPS is refused.
pub fn split_https(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let slash = rest.find('/')?;
    let (host, path) = rest.split_at(slash);
    (!host.is_empty() && !host.contains(['@', ':'])).then_some((host, path))
}

/// GET over HTTPS. `chunk` receives the body piece by piece with the announced length, if any.
/// Redirects (GitHub release assets move to a CDN host) are followed by WinHTTP, HTTPS only.
pub fn get(
    url: &str,
    accept: &str,
    mut chunk: impl FnMut(&[u8], Option<u64>) -> Result<(), String>,
) -> Result<(), String> {
    let (host, path) = split_https(url).ok_or("Only HTTPS addresses are allowed.")?;
    let (agent, host, path, verb) = (
        win::wide(USER_AGENT),
        win::wide(host),
        win::wide(path),
        win::wide("GET"),
    );
    let headers = win::wide(&format!("Accept: {accept}\r\n"));
    unsafe {
        // WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: system and per-user proxy settings.
        let session = open(
            WinHttpOpen(PCWSTR(agent.as_ptr()), 4, PCWSTR::null(), PCWSTR::null(), 0),
            "WinHttpOpen",
        )?;
        let _ = WinHttpSetTimeouts(session.0, 30_000, 30_000, 30_000, 60_000);
        let connection = open(
            WinHttpConnect(session.0, PCWSTR(host.as_ptr()), 443, 0),
            "Connect",
        )?;
        let request = open(
            WinHttpOpenRequest(
                connection.0,
                PCWSTR(verb.as_ptr()),
                PCWSTR(path.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                core::ptr::null_mut(),
                0x0080_0000, // WINHTTP_FLAG_SECURE
            ),
            "Request",
        )?;
        if !WinHttpSendRequest(
            request.0,
            PCWSTR(headers.as_ptr()),
            u32::MAX, // -1: the headers end with a null
            core::ptr::null_mut(),
            0,
            0,
            0,
        )
        .as_bool()
            || !WinHttpReceiveResponse(request.0, core::ptr::null_mut()).as_bool()
        {
            return Err(format!("Connection failed ({})", GetLastError()));
        }
        let mut status = 0u32;
        let mut size = 4u32;
        // WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER
        let _ = WinHttpQueryHeaders(
            request.0,
            19 | 0x2000_0000,
            PCWSTR::null(),
            &mut status as *mut u32 as LPVOID,
            &mut size,
            core::ptr::null_mut(),
        );
        if status != 200 {
            return Err(format!("HTTP {status}"));
        }
        let mut length = 0u64;
        let mut size = 8u32;
        // WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64
        let known = WinHttpQueryHeaders(
            request.0,
            5 | 0x0800_0000,
            PCWSTR::null(),
            &mut length as *mut u64 as LPVOID,
            &mut size,
            core::ptr::null_mut(),
        )
        .as_bool();
        let length = known.then_some(length);
        let mut buffer = vec![0u8; 128 * 1024];
        loop {
            let mut read = 0u32;
            if !WinHttpReadData(
                request.0,
                buffer.as_mut_ptr() as LPVOID,
                buffer.len() as u32,
                &mut read,
            )
            .as_bool()
            {
                return Err(format!("Download failed ({})", GetLastError()));
            }
            if read == 0 {
                return Ok(());
            }
            chunk(&buffer[..read as usize], length)?;
        }
    }
}

/// A small JSON document (a GitHub API answer), at most `max` bytes.
pub fn get_json(url: &str, max: usize) -> Result<serde_json::Value, String> {
    let mut body = Vec::new();
    get(url, "application/vnd.github+json", |part, _| {
        body.extend_from_slice(part);
        if body.len() > max {
            Err("Answer is too large.".into())
        } else {
            Ok(())
        }
    })?;
    serde_json::from_slice(&body).map_err(|e| e.to_string())
}

/// Streaming SHA-256 (CNG, BCRYPT_SHA256_ALG_HANDLE).
pub struct Sha256(BCRYPT_HASH_HANDLE);

impl Sha256 {
    pub fn new() -> Option<Self> {
        let mut hash = core::ptr::null_mut();
        let status = unsafe {
            BCryptCreateHash(
                0x41 as BCRYPT_ALG_HANDLE,
                &mut hash,
                core::ptr::null_mut(),
                0,
                core::ptr::null_mut(),
                0,
                0,
            )
        };
        (status.0 == 0).then_some(Self(hash))
    }

    pub fn update(&mut self, data: &[u8]) -> bool {
        // CNG takes a mutable pointer but only reads the input.
        unsafe { BCryptHashData(self.0, data.as_ptr() as PUCHAR, data.len() as u32, 0) }.0 == 0
    }

    pub fn finish(self) -> Option<[u8; 32]> {
        let mut out = [0u8; 32];
        let status = unsafe { BCryptFinishHash(self.0, out.as_mut_ptr(), 32, 0) };
        (status.0 == 0).then_some(out)
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        let _ = unsafe { BCryptDestroyHash(self.0) };
    }
}

/// `sha256:` and 64 hex digits, as GitHub reports an asset digest.
pub fn parse_digest(text: &str) -> Option<[u8; 32]> {
    let hex = text.strip_prefix("sha256:")?;
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

/// Compares without an early exit, as `CryptographicOperations.FixedTimeEquals`.
pub fn same_hash(a: &[u8; 32], b: &[u8; 32]) -> bool {
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// `v1.2.3` or `1.2.3`, nothing else.
pub fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let mut next = || -> Option<u32> {
        let part = parts.next()?;
        (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse().ok())
            .flatten()
    };
    let version = (next()?, next()?, next()?);
    parts.next().is_none().then_some(version)
}

fn version_block(path: &std::path::Path) -> Option<Vec<u8>> {
    let path = win::wide(&path.display().to_string());
    let mut ignored = 0u32;
    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(path.as_ptr()), &mut ignored) };
    if size == 0 {
        return None;
    }
    let mut block = vec![0u8; size as usize];
    unsafe { GetFileVersionInfoW(PCWSTR(path.as_ptr()), 0, size, block.as_mut_ptr() as LPVOID) }
        .as_bool()
        .then_some(block)
}

fn query(block: &[u8], name: &str) -> Option<(*const u8, u32)> {
    let name = win::wide(name);
    let mut pointer = core::ptr::null_mut();
    let mut length = 0u32;
    unsafe {
        VerQueryValueW(
            block.as_ptr() as LPCVOID,
            PCWSTR(name.as_ptr()),
            &mut pointer,
            &mut length,
        )
    }
    .as_bool()
    .then_some((pointer as *const u8, length))
    .filter(|(p, _)| !p.is_null())
}

/// The fixed FileVersion of an executable as four numbers.
pub fn file_version(path: &std::path::Path) -> Option<[u32; 4]> {
    let block = version_block(path)?;
    let (pointer, length) = query(&block, "\\")?;
    if (length as usize) < size_of::<VS_FIXEDFILEINFO>() {
        return None;
    }
    // Points into `block`, which lives until the end of this function.
    let info = unsafe { &*(pointer as *const VS_FIXEDFILEINFO) };
    Some([
        info.dwFileVersionMS >> 16,
        info.dwFileVersionMS & 0xFFFF,
        info.dwFileVersionLS >> 16,
        info.dwFileVersionLS & 0xFFFF,
    ])
}

/// `ProductName` from the first translation of the version resource.
pub fn product_name(path: &std::path::Path) -> Option<String> {
    let block = version_block(path)?;
    let (pointer, length) = query(&block, "\\VarFileInfo\\Translation")?;
    if length < 4 {
        return None;
    }
    let (language, codepage) = unsafe {
        let words = pointer as *const u16;
        (words.read_unaligned(), words.add(1).read_unaligned())
    };
    let key = format!("\\StringFileInfo\\{language:04x}{codepage:04x}\\ProductName");
    let (pointer, length) = query(&block, &key)?;
    let text = unsafe { std::slice::from_raw_parts(pointer as *const u16, length as usize) };
    Some(win::from_wide(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digests_versions_and_urls_parse_strictly() {
        let digest = format!("sha256:{}", "ab".repeat(32));
        assert_eq!(parse_digest(&digest), Some([0xAB; 32]));
        assert!(parse_digest("sha256:abc").is_none());
        assert!(parse_digest(&digest.replace("ab", "zz")).is_none());
        assert_eq!(parse_version("v1.16.7"), Some((1, 16, 7)));
        assert_eq!(parse_version("1.2.3"), Some((1, 2, 3)));
        for bad in ["v1.2", "1.2.3.4", "v1.2.3-beta", "v1..3", "v+1.2.3"] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
        assert_eq!(
            split_https("https://api.github.com/repos/x"),
            Some(("api.github.com", "/repos/x"))
        );
        assert!(split_https("http://github.com/x").is_none());
        assert!(split_https("https://user@github.com/x").is_none());
    }

    #[test]
    fn sha256_matches_the_known_answer() {
        let mut hash = Sha256::new().unwrap();
        assert!(hash.update(b"abc"));
        let expected =
            parse_digest("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
                .unwrap();
        assert!(same_hash(&hash.finish().unwrap(), &expected));
    }
}
