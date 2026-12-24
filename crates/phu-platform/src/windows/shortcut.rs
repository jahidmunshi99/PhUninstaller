//! Reads which program a shortcut starts.
//! <https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-shllink/>

use std::path::{Path, PathBuf};

/// No real shortcut is larger.
const MAX_BYTES: u64 = 1024 * 1024;
const HEADER: usize = 0x4c;
const HAS_ID_LIST: u32 = 1;
const HAS_LINK_INFO: u32 = 2;
/// From this size of its header on, the information holds Unicode texts too.
const UNICODE_HEADER: u32 = 0x24;

/// The program a `.lnk` file starts. `None` if it is no shortcut, or names no file on this computer.
pub fn program(file: &Path) -> Option<PathBuf> {
    let is_shortcut = file
        .extension()
        .is_some_and(|end| end.eq_ignore_ascii_case("lnk"));
    if !is_shortcut || std::fs::metadata(file).ok()?.len() > MAX_BYTES {
        return None;
    }
    target(&std::fs::read(file).ok()?).map(PathBuf::from)
}

fn target(bytes: &[u8]) -> Option<String> {
    if number(bytes, 0)? as usize != HEADER {
        return None;
    }
    let flags = number(bytes, 0x14)?;
    let mut start = HEADER;
    if flags & HAS_ID_LIST != 0 {
        let size = bytes.get(start..start + 2)?;
        start += 2 + usize::from(u16::from_le_bytes([size[0], size[1]]));
    }
    if flags & HAS_LINK_INFO == 0 {
        return None;
    }
    let info = bytes.get(start..)?;
    let info = info.get(..number(info, 0)? as usize)?;
    // Bit 0: the file is on a drive of this computer.
    if number(info, 8)? & 1 == 0 {
        return None;
    }
    if number(info, 4)? >= UNICODE_HEADER {
        let base = wide(info, number(info, 0x1c)? as usize)?;
        let rest = wide(info, number(info, 0x20)? as usize)?;
        return Some(base + &rest);
    }
    let base = narrow(info, number(info, 0x10)? as usize)?;
    let rest = narrow(info, number(info, 0x18)? as usize)?;
    Some(base + &rest)
}

fn number(bytes: &[u8], at: usize) -> Option<u32> {
    let bytes = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// Text in the old code page of the computer. Only signs that are the same in all of them.
fn narrow(bytes: &[u8], at: usize) -> Option<String> {
    let bytes = bytes.get(at..)?;
    let text = &bytes[..bytes.iter().position(|&byte| byte == 0)?];
    text.is_ascii()
        .then(|| String::from_utf8_lossy(text).into_owned())
}

fn wide(bytes: &[u8], at: usize) -> Option<String> {
    let signs: Vec<u16> = bytes
        .get(at..)?
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    let end = signs.iter().position(|&sign| sign == 0)?;
    String::from_utf16(&signs[..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shortcut with only the parts that are read.
    fn shortcut(base: &str, is_unicode: bool) -> Vec<u8> {
        let mut bytes = vec![0; HEADER];
        bytes[0] = HEADER as u8;
        bytes[0x14] = (HAS_ID_LIST | HAS_LINK_INFO) as u8;
        bytes.extend([3, 0, 9, 9, 9]);
        let header: u32 = if is_unicode { 0x24 } else { 0x1c };
        let text: Vec<u8> = if is_unicode {
            base.encode_utf16().flat_map(u16::to_le_bytes).collect()
        } else {
            base.bytes().collect()
        };
        let end = header + text.len() as u32;
        let size = end + 2;
        let fields = if is_unicode {
            vec![size, header, 1, 0, end, 0, end, header, end]
        } else {
            vec![size, header, 1, 0, header, 0, end]
        };
        bytes.extend(fields.into_iter().flat_map(u32::to_le_bytes));
        bytes.extend(text);
        bytes.extend([0, 0]);
        bytes
    }

    #[test]
    fn both_kinds_of_text_are_read() {
        for (path, is_unicode) in [(r"C:\Apps\a.exe", false), (r"C:\উদাহরণ\a.exe", true)]
        {
            assert_eq!(target(&shortcut(path, is_unicode)).as_deref(), Some(path));
        }
    }

    #[test]
    fn a_damaged_shortcut_names_nothing() {
        let whole = shortcut(r"C:\Apps\a.exe", true);
        for end in 0..whole.len() - 2 {
            let _ = target(&whole[..end]);
        }
        assert_eq!(target(&[]), None);
        assert_eq!(target(&whole[..HEADER + 20]), None);
        assert_eq!(target(b"not a shortcut at all, only some text"), None);
    }
}
