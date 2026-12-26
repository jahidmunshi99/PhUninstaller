//! The values below `Explorer\StartupApproved`, with which Windows switches a startup item.
//!
//! Microsoft does not document them. Firefox reads them in the same way: an even first byte means
//! on, an odd one means off.
//! <https://dxr.mozilla.org/mozilla-central/source/toolkit/modules/WindowsLaunchOnLogin.sys.mjs>

use phu_core::features::startup::StartupState;

/// Reads a value. An item without one was never switched, and starts.
pub fn state(value: Option<&[u8]>) -> StartupState {
    match value {
        None => StartupState::On,
        Some(bytes) => bytes
            .first()
            .map_or(StartupState::Unknown, |byte| (byte % 2 == 0).into()),
    }
}

/// The value that Task Manager would write. `time` is the moment in the count of Windows, and it is
/// kept only for an item that is off.
pub fn value(is_on: bool, time: u64) -> [u8; 12] {
    let mut bytes = [0; 12];
    bytes[0] = if is_on { 2 } else { 3 };
    if !is_on {
        bytes[4..].copy_from_slice(&time.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_byte_says_if_it_starts() {
        assert_eq!(state(None), StartupState::On);
        assert_eq!(state(Some(&[])), StartupState::Unknown);
        for (byte, expected) in [
            (0, StartupState::On),
            (2, StartupState::On),
            (6, StartupState::On),
            (1, StartupState::Off),
            (3, StartupState::Off),
            (7, StartupState::Off),
        ] {
            assert_eq!(state(Some(&[byte, 0, 0, 0])), expected, "{byte}");
        }
    }

    #[test]
    fn what_is_written_is_read_back() {
        assert_eq!(state(Some(&value(true, 5))), StartupState::On);
        assert_eq!(state(Some(&value(false, 5))), StartupState::Off);
        assert_eq!(value(true, 5), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(value(false, 0x0102), [3, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0]);
    }
}
