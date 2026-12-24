//! Takes the icon out of a program, a library or an `.ico` file.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, HBITMAP,
    HGDIOBJ, ReleaseDC,
};
use windows::Win32::UI::Shell::SHDefExtractIconW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::HSTRING;

/// Twice the size in the list, for sharp screens.
const SIZE: u32 = 64;

/// Bytes of one pixel: blue, green, red, and how solid it is.
const PIXEL: usize = 4;

/// Reads the icon as a PNG picture. `None` if there is none.
pub fn png(file: &Path, index: i32) -> Option<Vec<u8>> {
    if !file.is_file() {
        return None;
    }
    let mut pixels = pixels(file, index)?;
    for pixel in pixels.chunks_exact_mut(PIXEL) {
        pixel.swap(0, 2);
    }
    let mut picture = Vec::new();
    let mut encoder = png::Encoder::new(&mut picture, SIZE, SIZE);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels).ok()?;
    writer.finish().ok()?;
    Some(picture)
}

fn pixels(file: &Path, index: i32) -> Option<Vec<u8>> {
    let name = HSTRING::from(file);
    let mut icon = HICON::default();
    let mut parts = ICONINFO::default();
    // SAFETY: `name` lives until the call ends and the other pointers are to local variables. The
    // icon and both pictures are given back exactly once, below.
    unsafe {
        let result = SHDefExtractIconW(&name, index, 0, Some(&mut icon), None, SIZE);
        // S_FALSE means that there is no such icon, and leaves it empty.
        if result.is_err() || icon.is_invalid() {
            return None;
        }
        let has_parts = GetIconInfo(icon, &mut parts).is_ok();
        let pixels = has_parts.then(|| solid(read(parts.hbmColor)?, read(parts.hbmMask)?));
        for picture in [parts.hbmColor, parts.hbmMask] {
            if !picture.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(picture.0));
            }
        }
        let _ = DestroyIcon(icon);
        pixels.flatten()
    }
}

/// Old icons have no value for how solid a pixel is. Then the mask decides: white is empty.
fn solid(mut color: Vec<u8>, mask: Vec<u8>) -> Option<Vec<u8>> {
    if color.chunks_exact(PIXEL).all(|pixel| pixel[3] == 0) {
        for (pixel, mask) in color.chunks_exact_mut(PIXEL).zip(mask.chunks_exact(PIXEL)) {
            pixel[3] = if mask[0] == 0 { u8::MAX } else { 0 };
        }
    }
    Some(color)
}

/// Copies the pixels of a picture that has the size `SIZE`.
fn read(picture: HBITMAP) -> Option<Vec<u8>> {
    if picture.is_invalid() {
        return None;
    }
    let side = i32::try_from(SIZE).ok()?;
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).ok()?,
            biWidth: side,
            // Below zero means that the first row is the top one.
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    let mut pixels = vec![0_u8; (SIZE * SIZE) as usize * PIXEL];
    // SAFETY: the buffer has room for `SIZE` rows of `SIZE` pixels with four bytes, which is what
    // `info` asks for. The screen is given back.
    let rows = unsafe {
        let screen = GetDC(None);
        let rows = GetDIBits(
            screen,
            picture,
            0,
            SIZE,
            Some(pixels.as_mut_ptr().cast::<c_void>()),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        rows
    };
    (rows == side).then_some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_has_an_icon_and_a_text_file_has_none() {
        let windows = std::env::var("SystemRoot").unwrap();
        let picture = png(&Path::new(&windows).join("explorer.exe"), 0).unwrap();
        assert!(picture.starts_with(b"\x89PNG"));
        let folder = tempfile::tempdir().unwrap();
        let text = folder.path().join("a.txt");
        std::fs::write(&text, "no icon").unwrap();
        assert_eq!(png(&text, 0), None);
        assert_eq!(png(&folder.path().join("gone.exe"), 0), None);
    }
}
