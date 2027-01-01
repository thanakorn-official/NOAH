//! What a program looks like, as Windows itself draws it, and which programs the Start menu has.

use serde::Serialize;
use std::path::Path;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItemImageFactory,
    KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING, SIIGBF_ICONONLY,
};
use windows::core::{HSTRING, Result};

/// The folder in which Windows has every program of the Start menu, by the name it knows each by.
const APPS: &str = r"shell:AppsFolder\";
/// Sharp at the largest size a tile shows it in.
const SIDE: i32 = 144;

/// A program of the Start menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct App {
    pub path: String,
    pub name: String,
}

/// Where the program is that Windows knows by this name.
pub fn app(known_as: &str) -> String {
    format!("{APPS}{known_as}")
}

/// Whether there is such a file or folder, or such a program in the Start menu. What the Store puts beside the programs
/// leads nowhere by itself, but Windows opens it.
pub fn is_there(path: &str) -> bool {
    if !path.starts_with(APPS) {
        return Path::new(path).symlink_metadata().is_ok();
    }
    with_shell({
        let path = HSTRING::from(path);
        // SAFETY: a plain call on a thread that has COM.
        move || unsafe { SHCreateItemFromParsingName::<_, _, IShellItem>(&path, None) }.is_ok()
    })
    .unwrap_or_default()
}

/// The shell is asked on a thread of its own, set up as the shell wants it.
fn with_shell<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    std::thread::spawn(move || {
        // SAFETY: undone on the same thread, after the last use.
        let ready = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let done = work();
        if ready {
            unsafe { CoUninitialize() };
        }
        done
    })
    .join()
    .ok()
}

/// By name, without what only takes a program away again.
pub fn apps() -> Vec<App> {
    let all = with_shell(|| list().unwrap_or_default()).unwrap_or_default();
    let mut all: Vec<App> = all
        .into_iter()
        .filter(|app| !is_removal(&app.name))
        .collect();
    all.sort_by_cached_key(|app| app.name.to_lowercase());
    all
}

fn is_removal(name: &str) -> bool {
    let name = name.to_lowercase();
    ["uninstall", "ถอนการติดตั้ง"]
        .iter()
        .any(|word| name.contains(word))
}

fn list() -> Result<Vec<App>> {
    let mut apps = Vec::new();
    // SAFETY: calls on live interfaces of this thread.
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let all: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut next = [None];
        while all.Next(&mut next, None).is_ok() {
            let Some(item) = next[0].take() else { break };
            let text = |kind| text_of(&item, kind);
            if let (Ok(name), Ok(known_as)) =
                (text(SIGDN_NORMALDISPLAY), text(SIGDN_PARENTRELATIVEPARSING))
            {
                let path = app(&known_as);
                apps.push(App { path, name });
            }
        }
    }
    Ok(apps)
}

/// # Safety
/// The item belongs to this thread.
unsafe fn text_of(item: &IShellItem, kind: SIGDN) -> Result<String> {
    // SAFETY: the text is ours to free, after it was copied.
    unsafe {
        let text = item.GetDisplayName(kind)?;
        let copy = text.to_string();
        CoTaskMemFree(Some(text.0.cast()));
        Ok(copy?)
    }
}

/// The picture of a file, a shortcut or a program of the Start menu, as PNG.
pub fn draw(path: &str) -> Option<Vec<u8>> {
    let path = HSTRING::from(path);
    with_shell(move || {
        // SAFETY: calls on live interfaces of this thread; the bitmap is ours to delete.
        unsafe {
            let item: IShellItemImageFactory = SHCreateItemFromParsingName(&path, None).ok()?;
            let size = SIZE { cx: SIDE, cy: SIDE };
            let bitmap = item.GetImage(size, SIIGBF_ICONONLY).ok()?;
            let picture = Picture::of(bitmap);
            let _ = DeleteObject(bitmap.into());
            picture?.cropped().png()
        }
    })?
}

/// A PNG as the address of a picture, for a page.
pub fn address(picture: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64(picture))
}

fn base64(bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let all = (0..3).fold(0u32, |all, at| {
            all << 8 | u32::from(part.get(at).copied().unwrap_or_default())
        });
        for at in 0..4 {
            text.push(match at <= part.len() {
                true => SIGNS[(all >> (18 - 6 * at) & 63) as usize] as char,
                false => '=',
            });
        }
    }
    text
}

/// Red, green, blue and how solid, row by row.
#[derive(Debug, PartialEq)]
struct Picture {
    width: usize,
    height: usize,
    dots: Vec<[u8; 4]>,
}

impl Picture {
    /// # Safety
    /// The bitmap is there and not in use elsewhere.
    unsafe fn of(bitmap: HBITMAP) -> Option<Self> {
        let mut about = BITMAP::default();
        let size = size_of::<BITMAP>() as i32;
        // SAFETY: each call is told how large the memory is that it writes to.
        unsafe {
            if GetObjectW(bitmap.into(), size, Some((&raw mut about).cast())) == 0 {
                return None;
            }
            let (width, height) = (about.bmWidth, about.bmHeight.abs());
            if !(1..=1024).contains(&width) || !(1..=1024).contains(&height) {
                return None;
            }
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    // From the top down.
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut dots = vec![[0u8; 4]; (width * height) as usize];
            let screen = CreateCompatibleDC(None);
            let lines = GetDIBits(
                screen,
                bitmap,
                0,
                height as u32,
                Some(dots.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            let _ = DeleteDC(screen);
            (lines == height).then(|| Self {
                width: width as usize,
                height: height as usize,
                dots: plain(dots),
            })
        }
    }

    /// Without the empty ground around a picture that is much smaller than it could be: old programs only have
    /// small ones, and Windows puts those into the middle.
    fn cropped(self) -> Self {
        let solid = |at: &usize| self.dots[*at][3] > 8;
        let inside = (0..self.dots.len()).filter(solid);
        let center = (
            (self.width - 1) as f32 / 2.0,
            (self.height - 1) as f32 / 2.0,
        );
        let reach = inside.fold(0.0f32, |reach, at| {
            let x = (at % self.width) as f32 - center.0;
            let y = (at / self.width) as f32 - center.1;
            reach.max(x.abs()).max(y.abs())
        });
        let side = (reach * 2.0 + 1.0).ceil() as usize;
        let room = self.width.min(self.height);
        if side < 8 || side * 10 > room * 7 {
            return self;
        }
        let (left, top) = ((self.width - side) / 2, (self.height - side) / 2);
        let rows = (top..top + side).flat_map(|y| &self.dots[y * self.width + left..][..side]);
        Self {
            dots: rows.copied().collect(),
            width: side,
            height: side,
        }
    }

    fn png(&self) -> Option<Vec<u8>> {
        let mut file = Vec::new();
        let mut png = png::Encoder::new(&mut file, self.width as u32, self.height as u32);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        let mut writer = png.write_header().ok()?;
        writer.write_image_data(self.dots.as_flattened()).ok()?;
        drop(writer);
        Some(file)
    }
}

/// From the order of Windows, with colours already made darker where they are not solid.
fn plain(mut dots: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    // Pictures from before there was such a thing say nothing about it.
    let silent = dots.iter().all(|dot| dot[3] == 0);
    for dot in &mut dots {
        let [blue, green, red, solid] = *dot;
        let solid = if silent { 255 } else { solid };
        let full = |part: u8| match solid {
            0 => 0,
            solid => (u32::from(part) * 255 / u32::from(solid)).min(255) as u8,
        };
        *dot = [full(red), full(green), full(blue), solid];
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const NONE: [u8; 4] = [0; 4];

    #[test]
    fn colours_come_out_as_they_went_in() {
        // Half solid red, as Windows keeps it, beside nothing at all.
        assert_eq!(
            plain(vec![[0, 0, 128, 128], [0; 4]]),
            [[255, 0, 0, 128], NONE]
        );
        assert_eq!(plain(vec![[1, 2, 3, 0]]), [[3, 2, 1, 255]]);
    }

    #[test]
    fn a_small_picture_loses_the_ground_around_it() {
        let side = 40;
        let picture = |from: usize, to: usize| Picture {
            width: side,
            height: side,
            dots: (0..side * side)
                .map(|at| {
                    let inside = |at: usize| (from..to).contains(&at);
                    if inside(at % side) && inside(at / side) {
                        RED
                    } else {
                        NONE
                    }
                })
                .collect(),
        };
        let small = picture(12, 28).cropped();
        assert_eq!((small.width, small.height), (16, 16));
        assert!(small.dots.iter().all(|dot| *dot == RED));
        assert_eq!(picture(2, 38).cropped().width, side);
        assert_eq!(picture(0, 0).cropped().width, side);
        assert!(small.png().unwrap().starts_with(b"\x89PNG"));
    }

    #[test]
    fn pictures_are_written_as_an_address() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"\xff\xfe\xfdfoobar", "//79Zm9vYmFy"),
        ] {
            assert_eq!(base64(bytes), text);
        }
    }

    #[test]
    fn windows_draws_its_own_programs_and_lists_them() {
        let system = std::env::var("SystemRoot").unwrap();
        let notepad = format!(r"{system}\System32\notepad.exe");
        assert!(draw(&notepad).unwrap().starts_with(b"\x89PNG"));
        assert!(is_there(&notepad) && !is_there(r"C:\no\such.exe"));
        assert!(!is_there(&app("no such program")));
        assert_eq!(draw(r"C:\no\such.exe"), None);
        let apps = apps();
        assert!(apps.iter().all(|app| !app.name.is_empty()));
        if let Some(first) = apps.first() {
            assert!(is_there(&first.path), "{first:?}");
        }
    }
}
