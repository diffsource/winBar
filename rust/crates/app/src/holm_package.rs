//! Strict, bounded extraction of the optional Holm Local release package.
//! The release ZIP is authenticated by GitHub's SHA-256 digest before this module sees it.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const MAX_ZIP: u64 = 400 * 1024 * 1024;
const MAX_UNPACKED: u64 = 400 * 1024 * 1024;
const MAX_EXE: u64 = 350 * 1024 * 1024;
const MAX_DOCUMENT: u64 = 4 * 1024 * 1024;
const MAX_ENTRIES: usize = 96;
const MAX_NAME: usize = 240;
const INVALID: &str = "Holm package has invalid or unsafe files.";
const UNPACK: &str = "Holm package could not be unpacked.";

#[derive(Debug, PartialEq)]
struct Entry {
    name: String,
    size: u64,
}

fn bad() -> String {
    INVALID.into()
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset + 2)?.try_into().ok()?,
    ))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn read_at<R: Read + Seek>(reader: &mut R, offset: u64, bytes: &mut [u8]) -> Result<(), String> {
    reader.seek(SeekFrom::Start(offset)).map_err(|_| bad())?;
    reader.read_exact(bytes).map_err(|_| bad())
}

fn safe_name(name: &str) -> bool {
    if name.is_empty()
        || name.len() > MAX_NAME
        || !name.is_ascii()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
    {
        return false;
    }
    if name.split('/').any(|segment| {
        let device = segment
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.ends_with('.')
            || matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (device.len() == 4
                && (device.starts_with("COM") || device.starts_with("LPT"))
                && device.as_bytes()[3].is_ascii_digit()
                && device.as_bytes()[3] != b'0')
    }) {
        return false;
    }
    matches!(
        name,
        "Holm.exe"
            | "LICENSE"
            | "NOTICE"
            | "THIRD-PARTY-NOTICES.txt"
            | "LIESMICH.txt"
            | "SECURITY.md"
            | "CHANGELOG.md"
            | "CONTRIBUTORS.md"
            | "docs/usage.png"
    ) || {
        let parts = name.split('/').collect::<Vec<_>>();
        parts.len() == 3
            && parts[0] == "licenses"
            && !parts[1].is_empty()
            && matches!(
                parts[2].to_ascii_lowercase().as_str(),
                "license"
                    | "license.txt"
                    | "license.md"
                    | "third-party-notices.txt"
                    | "thirdpartynotices.txt"
                    | "copying"
                    | "notice"
                    | "notice.txt"
            )
    }
}

/// Verify every central and local header before invoking the system ZIP extractor. Only files
/// known to the fork's release package are accepted, and all paths are ASCII relative paths.
fn inspect<R: Read + Seek>(reader: &mut R, length: u64) -> Result<Vec<Entry>, String> {
    if !(22..=MAX_ZIP).contains(&length) {
        return Err(bad());
    }
    let tail_length = length.min(22 + 65_535) as usize;
    let tail_start = length - tail_length as u64;
    let mut tail = vec![0; tail_length];
    read_at(reader, tail_start, &mut tail)?;
    let end = (0..=tail_length - 22)
        .rev()
        .find(|&at| {
            u32_at(&tail, at) == Some(0x0605_4B50)
                && u16_at(&tail, at + 20)
                    .is_some_and(|comment| at + 22 + comment as usize == tail_length)
        })
        .ok_or_else(bad)?;
    let eocd = &tail[end..end + 22];
    let count = u16_at(eocd, 10).ok_or_else(bad)? as usize;
    if u16_at(eocd, 4) != Some(0)
        || u16_at(eocd, 6) != Some(0)
        || u16_at(eocd, 8) != Some(count as u16)
        || !(4..=MAX_ENTRIES).contains(&count)
    {
        return Err(bad());
    }
    let central_size = u32_at(eocd, 12).ok_or_else(bad)? as u64;
    let central_start = u32_at(eocd, 16).ok_or_else(bad)? as u64;
    let central_end = central_start.checked_add(central_size).ok_or_else(bad)?;
    if central_end != tail_start + end as u64 {
        return Err(bad());
    }

    let mut at = central_start;
    let mut entries = Vec::with_capacity(count);
    let mut names = HashSet::new();
    let mut payloads = Vec::with_capacity(count);
    let mut unpacked = 0u64;
    for _ in 0..count {
        if at.checked_add(46).is_none_or(|end| end > central_end) {
            return Err(bad());
        }
        let mut fixed = [0u8; 46];
        read_at(reader, at, &mut fixed)?;
        if u32_at(&fixed, 0) != Some(0x0201_4B50) {
            return Err(bad());
        }
        let flags = u16_at(&fixed, 8).ok_or_else(bad)?;
        let method = u16_at(&fixed, 10).ok_or_else(bad)?;
        let compressed = u32_at(&fixed, 20).ok_or_else(bad)? as u64;
        let size = u32_at(&fixed, 24).ok_or_else(bad)? as u64;
        let name_length = u16_at(&fixed, 28).ok_or_else(bad)? as usize;
        let extra_length = u16_at(&fixed, 30).ok_or_else(bad)? as u64;
        let comment_length = u16_at(&fixed, 32).ok_or_else(bad)? as u64;
        let external = u32_at(&fixed, 38).ok_or_else(bad)?;
        let local_offset = u32_at(&fixed, 42).ok_or_else(bad)? as u64;
        let next = at
            .checked_add(46 + name_length as u64)
            .and_then(|value| value.checked_add(extra_length + comment_length))
            .ok_or_else(bad)?;
        if next > central_end
            || name_length == 0
            || name_length > MAX_NAME
            || flags != 0
            || !matches!(method, 0 | 8)
            || compressed == 0
            || size == 0
            || (method == 0 && compressed != size)
            || extra_length != 0
            || comment_length != 0
            || u16_at(&fixed, 34) != Some(0)
            || ((external | (external >> 16)) & (0x10 | 0x400)) != 0
        {
            return Err(bad());
        }
        let unix_mode = (external >> 16) as u16;
        if unix_mode & 0xF000 != 0 && unix_mode & 0xF000 != 0x8000 {
            return Err(bad());
        }
        let mut raw_name = vec![0u8; name_length];
        read_at(reader, at + 46, &mut raw_name)?;
        let name = std::str::from_utf8(&raw_name).map_err(|_| bad())?;
        if !safe_name(name) || !names.insert(name.to_ascii_lowercase()) {
            return Err(bad());
        }
        let limit = if name == "Holm.exe" {
            MAX_EXE
        } else {
            MAX_DOCUMENT
        };
        unpacked = unpacked.checked_add(size).ok_or_else(bad)?;
        if size > limit || unpacked > MAX_UNPACKED {
            return Err(bad());
        }

        let mut local = [0u8; 30];
        read_at(reader, local_offset, &mut local)?;
        let local_name_length = u16_at(&local, 26).ok_or_else(bad)? as usize;
        let local_extra_length = u16_at(&local, 28).ok_or_else(bad)? as u64;
        let data_start = local_offset
            .checked_add(30 + local_name_length as u64)
            .and_then(|value| value.checked_add(local_extra_length))
            .ok_or_else(bad)?;
        let data_end = data_start.checked_add(compressed).ok_or_else(bad)?;
        if u32_at(&local, 0) != Some(0x0403_4B50)
            || u16_at(&local, 6) != Some(flags)
            || u16_at(&local, 8) != Some(method)
            || local_name_length != name_length
            || local_extra_length != 0
            || data_end > central_start
        {
            return Err(bad());
        }
        let mut local_name = vec![0u8; local_name_length];
        read_at(reader, local_offset + 30, &mut local_name)?;
        if local_name != raw_name {
            return Err(bad());
        }
        if u32_at(&local, 14) != u32_at(&fixed, 16)
            || u32_at(&local, 18) != u32_at(&fixed, 20)
            || u32_at(&local, 22) != u32_at(&fixed, 24)
        {
            return Err(bad());
        }
        payloads.push((local_offset, data_end));
        entries.push(Entry {
            name: name.to_string(),
            size,
        });
        at = next;
    }
    if at != central_end
        || !["Holm.exe", "LICENSE", "NOTICE", "THIRD-PARTY-NOTICES.txt"]
            .iter()
            .all(|required| names.contains(&required.to_ascii_lowercase()))
        || !entries
            .iter()
            .any(|entry| entry.name.starts_with("licenses/"))
    {
        return Err(bad());
    }
    payloads.sort_unstable_by_key(|range| range.0);
    if payloads.windows(2).any(|ranges| ranges[0].1 > ranges[1].0) {
        return Err(bad());
    }
    Ok(entries)
}

fn check_extracted(directory: &Path, entries: &[Entry]) -> Result<(), String> {
    let mut expected = entries
        .iter()
        .map(|entry| (entry.name.clone(), entry.size))
        .collect::<std::collections::HashMap<_, _>>();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for item in fs::read_dir(&folder).map_err(|_| UNPACK.to_string())? {
            let item = item.map_err(|_| UNPACK.to_string())?;
            let path = item.path();
            let metadata = fs::symlink_metadata(&path).map_err(|_| UNPACK.to_string())?;
            let relative = path
                .strip_prefix(directory)
                .map_err(|_| UNPACK.to_string())?
                .to_str()
                .ok_or_else(|| UNPACK.to_string())?
                .replace('\\', "/");
            if metadata.file_type().is_symlink() {
                return Err(UNPACK.into());
            }
            if metadata.is_dir() {
                if !entries
                    .iter()
                    .any(|entry| entry.name.starts_with(&(relative.clone() + "/")))
                {
                    return Err(UNPACK.into());
                }
                pending.push(path);
            } else if !metadata.is_file() || expected.remove(&relative) != Some(metadata.len()) {
                return Err(UNPACK.into());
            }
        }
    }
    if expected.is_empty() {
        Ok(())
    } else {
        Err(UNPACK.into())
    }
}

/// Extracts into a newly created, empty staging directory. A verified manifest is checked
/// again after extraction, before the caller can make this directory the live installation.
pub(crate) fn unpack(zip: &Path, destination: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let mut file = File::open(zip).map_err(|e| e.to_string())?;
    let length = file.metadata().map_err(|e| e.to_string())?.len();
    let entries = inspect(&mut file, length)?;
    fs::create_dir(destination).map_err(|e| e.to_string())?;
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let status = std::process::Command::new(format!(r"{windows}\System32\tar.exe"))
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(destination)
        .creation_flags(0x0800_0000)
        .status()
        .map_err(|_| UNPACK.to_string())?;
    if !status.success() {
        return Err(UNPACK.into());
    }
    check_extracted(destination, &entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut data = Vec::new();
        let mut central = Vec::new();
        for &(name, body) in files {
            let offset = data.len() as u32;
            data.extend(0x0403_4B50u32.to_le_bytes());
            data.extend(20u16.to_le_bytes());
            data.extend(0u16.to_le_bytes());
            data.extend(0u16.to_le_bytes());
            data.extend(0u16.to_le_bytes());
            data.extend(0u16.to_le_bytes());
            data.extend(0u32.to_le_bytes());
            data.extend((body.len() as u32).to_le_bytes());
            data.extend((body.len() as u32).to_le_bytes());
            data.extend((name.len() as u16).to_le_bytes());
            data.extend(0u16.to_le_bytes());
            data.extend(name.as_bytes());
            data.extend(body);
            central.extend(0x0201_4B50u32.to_le_bytes());
            central.extend(20u16.to_le_bytes());
            central.extend(20u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u32.to_le_bytes());
            central.extend((body.len() as u32).to_le_bytes());
            central.extend((body.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u32.to_le_bytes());
            central.extend(offset.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let start = data.len() as u32;
        let count = files.len() as u16;
        data.extend(&central);
        data.extend(0x0605_4B50u32.to_le_bytes());
        data.extend(0u16.to_le_bytes());
        data.extend(0u16.to_le_bytes());
        data.extend(count.to_le_bytes());
        data.extend(count.to_le_bytes());
        data.extend((central.len() as u32).to_le_bytes());
        data.extend(start.to_le_bytes());
        data.extend(0u16.to_le_bytes());
        data
    }

    fn package<'a>() -> [(&'a str, &'a [u8]); 5] {
        [
            ("Holm.exe", b"exe"),
            ("LICENSE", b"license"),
            ("NOTICE", b"notice"),
            ("THIRD-PARTY-NOTICES.txt", b"dependencies"),
            ("licenses/example/LICENSE.txt", b"package license"),
        ]
    }

    fn inspect_bytes(bytes: &[u8]) -> Result<Vec<Entry>, String> {
        inspect(&mut Cursor::new(bytes), bytes.len() as u64)
    }

    #[test]
    fn accepts_complete_portable_package() {
        let zip = zip(&package());
        let entries = inspect_bytes(&zip).unwrap();
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0].name, "Holm.exe");
    }

    #[test]
    fn rejects_missing_notices_and_unsafe_paths() {
        for files in [
            vec![
                ("Holm.exe", b"exe".as_slice()),
                ("LICENSE", b"license"),
                ("NOTICE", b"notice"),
                ("licenses/example/LICENSE.txt", b"package license"),
            ],
            vec![
                ("Holm.exe", b"exe".as_slice()),
                ("LICENSE", b"license"),
                ("NOTICE", b"notice"),
                ("THIRD-PARTY-NOTICES.txt", b"dependencies"),
            ],
        ] {
            assert!(inspect_bytes(&zip(&files)).is_err());
        }
        for name in [
            "../evil.txt",
            "/Holm.exe",
            "licenses/../LICENSE.txt",
            "licenses\\example\\LICENSE.txt",
            "licenses/example/../../evil.txt",
            "licenses/example/evil.exe",
            "licenses/CON/LICENSE.txt",
            "licenses/COM1/LICENSE.txt",
        ] {
            let mut files = package().to_vec();
            files.push((name, b"evil"));
            assert!(inspect_bytes(&zip(&files)).is_err(), "accepted {name}");
        }
    }

    #[test]
    fn rejects_mismatched_local_header_and_unix_symlink() {
        let mut data = zip(&package());
        data[30] = b'X'; // First local filename differs from the central directory.
        assert!(inspect_bytes(&data).is_err());

        let mut data = zip(&package());
        let central_start = u32_at(&data, data.len() - 6).unwrap() as usize;
        data[central_start + 40..central_start + 42].copy_from_slice(&0o120777u16.to_le_bytes()); // Symlink even with a DOS creator.
        assert!(inspect_bytes(&data).is_err());

        let mut data = zip(&package());
        let central_start = u32_at(&data, data.len() - 6).unwrap() as usize;
        data[central_start + 5] = 3; // Unix creator.
        data[central_start + 40..central_start + 42].copy_from_slice(&0o120777u16.to_le_bytes()); // Symlink file type.
        assert!(inspect_bytes(&data).is_err());
    }
}
