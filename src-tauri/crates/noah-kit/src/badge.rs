//! A tray icon that says a number, such as "64". It is drawn at the very size Windows shows it in, so it
//! stays sharp, and in a colour that can be read on the taskbar of the moment.

use tauri::image::Image;
use windows::Win32::Foundation::{COLORREF, SIZE};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, FF_DONTCARE, FW_BOLD, GdiFlush, GetTextExtentPoint32W, OUT_DEFAULT_PRECIS,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT, TextOutW,
};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::SM_CXSMICON;
use windows::core::HSTRING;
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Plain,
    Good,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bar {
    None,
    /// Below the number, filled this much, from 0 to 1.
    Level(f32),
    /// The red head of a calendar sheet, above the number.
    Sheet,
}

type Rgb = [u8; 3];

/// Whether the taskbar is light, which is a setting of its own beside the one for programs.
pub fn light_taskbar() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_value::<u32, _>("SystemUsesLightTheme"))
        .is_ok_and(|light| light == 1)
}

fn ink(mood: Mood, light: bool) -> Rgb {
    match (mood, light) {
        (Mood::Plain, true) => [0x25, 0x23, 0x27],
        (Mood::Plain, false) => [0xf6, 0xf4, 0xf6],
        (Mood::Good, true) => [0x1d, 0x7a, 0x48],
        (Mood::Good, false) => [0x5f, 0xd6, 0x93],
        (Mood::Bad, true) => [0xb8, 0x30, 0x1f],
        (Mood::Bad, false) => [0xff, 0x8a, 0x7a],
    }
}

/// The tray icon for `text`, which should have no more than three characters.
pub fn draw(text: &str, mood: Mood, bar: Bar) -> Image<'static> {
    // No fear of a wrong size: Windows scales an icon that does not fit.
    let side = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()) }.clamp(16, 64);
    let side = side as usize;
    Image::new_owned(
        picture(text, ink(mood, light_taskbar()), bar, side),
        side as u32,
        side as u32,
    )
}

fn picture(text: &str, ink: Rgb, bar: Bar, side: usize) -> Vec<u8> {
    let mut out = vec![0; side * side * 4];
    let mut set = |x: usize, y: usize, [r, g, b]: Rgb, alpha: u8| {
        out[(y * side + x) * 4..][..4].copy_from_slice(&[r, g, b, alpha]);
    };
    let thick = (side as f32 * 0.17).round() as usize;
    let (top, height) = match bar {
        Bar::None => (0, side),
        Bar::Level(share) => {
            let full = (share.clamp(0.0, 1.0) * side as f32).round() as usize;
            for y in side - thick..side {
                for x in 0..side {
                    set(x, y, ink, if x < full { 255 } else { 90 });
                }
            }
            (0, side - thick - 1)
        }
        Bar::Sheet => {
            for y in 0..thick {
                for x in 0..side {
                    set(x, y, [0xe2, 0x57, 0x4c], 255);
                }
            }
            (thick + 1, side - thick - 1)
        }
    };
    let glyphs = largest(text, side, height);
    let (left, top) = (
        (side - glyphs.width) / 2,
        top + (height - glyphs.height) / 2,
    );
    for y in 0..glyphs.height {
        for x in 0..glyphs.width {
            let alpha = glyphs.cover[y * glyphs.width + x];
            if alpha > 0 {
                set(left + x, top + y, ink, alpha);
            }
        }
    }
    out
}

/// Text cut to its ink: how much of each pixel it covers.
struct Glyphs {
    width: usize,
    height: usize,
    cover: Vec<u8>,
}

/// The text as large as fits.
fn largest(text: &str, width: usize, height: usize) -> Glyphs {
    (6..=height as i32 * 2)
        .rev()
        .map(|em| glyphs(text, em))
        .find(|glyphs| glyphs.width <= width && glyphs.height <= height)
        .unwrap_or(Glyphs {
            width: 0,
            height: 0,
            cover: Vec::new(),
        })
}

fn glyphs(text: &str, em: i32) -> Glyphs {
    let text: Vec<u16> = text.encode_utf16().collect();
    let mut size = SIZE::default();
    let mut pixels = Vec::new();
    // Everything made here is given back here, and `bits` is read only while its bitmap lives.
    unsafe {
        let dc = CreateCompatibleDC(None);
        let font = CreateFontW(
            -em,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            FF_DONTCARE.0.into(),
            &HSTRING::from("Bahnschrift SemiCondensed"),
        );
        let old_font = SelectObject(dc, font.into());
        let _ = GetTextExtentPoint32W(dc, &text, &mut size);
        size.cx += 4;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.cx,
                biHeight: -size.cy,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        if let Ok(bitmap) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
            let old_bitmap = SelectObject(dc, bitmap.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x00ff_ffff));
            let _ = TextOutW(dc, 2, 0, &text);
            let _ = GdiFlush();
            let count = (size.cx * size.cy) as usize;
            pixels = std::slice::from_raw_parts(bits.cast::<[u8; 4]>(), count)
                .iter()
                .map(|[_, green, ..]| *green)
                .collect();
            SelectObject(dc, old_bitmap);
            let _ = DeleteObject(bitmap.into());
        }
        SelectObject(dc, old_font);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
    }
    cut(&pixels, size.cx as usize)
}

fn cut(pixels: &[u8], width: usize) -> Glyphs {
    let inked = |&(_, alpha): &(usize, &u8)| *alpha > 24;
    let at = || pixels.iter().enumerate().filter(inked);
    let (Some(left), Some(right)) = (
        at().map(|(i, _)| i % width).min(),
        at().map(|(i, _)| i % width).max(),
    ) else {
        return Glyphs {
            width: 0,
            height: 0,
            cover: Vec::new(),
        };
    };
    let (top, bottom) = (
        at().next().map_or(0, |(i, _)| i / width),
        at().next_back().map_or(0, |(i, _)| i / width),
    );
    Glyphs {
        width: right - left + 1,
        height: bottom - top + 1,
        cover: (top..=bottom)
            .flat_map(|y| pixels[y * width + left..=y * width + right].iter().copied())
            .collect(),
    }
}

/// `icon` with a dot in its lower left corner, for a program that is connected or at work.
pub fn dot(icon: &Image<'_>, mood: Mood) -> Image<'static> {
    let (width, height) = (icon.width(), icon.height());
    let mut out = icon.rgba().to_vec();
    let colour = match mood {
        Mood::Plain => [0x93, 0x8c, 0x94],
        Mood::Good => [0x2f, 0xb5, 0x6c],
        Mood::Bad => [0xe0, 0x52, 0x3f],
    };
    let round = height as f32 * 0.23;
    let (cx, cy) = (round + 0.5, height as f32 - round - 0.5);
    for (at, pixel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (
            (at as u32 % width) as f32 + 0.5,
            (at as u32 / width) as f32 + 0.5,
        );
        let away = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        // A gap around the dot, so that it can be told from the picture on any taskbar.
        let gap = (away - round - 1.5).clamp(0.0, 1.0);
        pixel[3] = (f32::from(pixel[3]) * gap) as u8;
        let cover = (round + 0.5 - away).clamp(0.0, 1.0);
        if cover > 0.0 {
            pixel[..3].copy_from_slice(&colour);
            pixel[3] = (cover * 255.0) as u8;
        }
    }
    Image::new_owned(out, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_fills_the_icon_at_every_size() {
        for side in [16, 20, 24, 32] {
            for text in ["7", "64", "100"] {
                let out = picture(text, [1, 2, 3], Bar::None, side);
                let inked: Vec<_> = (0..side * side).filter(|i| out[i * 4 + 3] > 24).collect();
                let across = inked.iter().map(|i| i % side).max().unwrap()
                    - inked.iter().map(|i| i % side).min().unwrap()
                    + 1;
                let down = inked.last().unwrap() / side - inked[0] / side + 1;
                assert!(
                    across > side * 3 / 4 || down > side * 3 / 4,
                    "{text} at {side}: {across}x{down}"
                );
            }
        }
    }

    #[test]
    fn the_bar_is_as_long_as_the_level() {
        let out = picture("50", [1, 2, 3], Bar::Level(0.5), 32);
        let bottom: Vec<_> = (0..32).map(|x| out[(31 * 32 + x) * 4 + 3]).collect();
        assert!(bottom[..16].iter().all(|a| *a == 255) && bottom[16..].iter().all(|a| *a == 90));
        // One line stays free between it and the number.
        assert!((0..32).all(|x| out[(26 * 32 + x) * 4 + 3] == 0));
    }

    #[test]
    fn a_dot_covers_only_its_corner() {
        let icon = Image::new_owned([9, 9, 9, 255].repeat(32 * 32), 32, 32);
        let out = dot(&icon, Mood::Good);
        let at = |x: usize, y: usize| &out.rgba()[(y * 32 + x) * 4..][..4];
        assert_eq!(at(7, 24), [0x2f, 0xb5, 0x6c, 255]);
        assert_eq!(at(31, 0), [9, 9, 9, 255]);
    }

    /// Writes the icons to look at: `cargo test -p noah-kit -- --ignored look`.
    #[test]
    #[ignore = "makes a file to look at"]
    fn look() {
        let folder = std::env::temp_dir().join("noah-badges");
        std::fs::create_dir_all(&folder).unwrap();
        for side in [16, 32] {
            for (light, ground) in [(true, "light"), (false, "dark")] {
                for (name, text, mood, bar) in [
                    ("plain", "64", Mood::Plain, Bar::Level(0.64)),
                    ("low", "9", Mood::Bad, Bar::Level(0.09)),
                    ("full", "100", Mood::Good, Bar::Level(1.0)),
                    ("day", "26", Mood::Plain, Bar::Sheet),
                    ("ports", "3", Mood::Plain, Bar::None),
                ] {
                    let out = picture(text, ink(mood, light), bar, side);
                    std::fs::write(folder.join(format!("{ground}-{side}-{name}.rgba")), out)
                        .unwrap();
                }
            }
        }
    }
}
