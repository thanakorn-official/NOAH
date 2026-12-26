//! The Recycle Bin. Whatever it cannot take is not deleted at all.
use crate::Refusal;
use crate::place::{self, join, split};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use windows::Win32::Foundation::E_ABORT;
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, MOVE_FILE_FLAGS, MoveFileExW};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FILEOPERATION_FLAGS, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
    FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE, FileOperation, IFileOperation,
    IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem,
    SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows_core::{HRESULT, HSTRING, PCWSTR, Ref, Result as Done, implement};

pub trait Bin: Send + Sync {
    /// Returns where it is now, for `take`.
    fn put(&self, path: &Path) -> Result<PathBuf, Refusal>;
    fn take(&self, place: &Path, back: &Path) -> Result<(), Refusal>;
}

/// Moves within a drive, and never over something.
pub fn rename(from: &str, to: &str) -> Result<(), Refusal> {
    let (from, to) = (place::wide(from), place::wide(to));
    let done = unsafe {
        MoveFileExW(
            PCWSTR(from.as_ptr()),
            PCWSTR(to.as_ptr()),
            MOVE_FILE_FLAGS(8),
        )
    };
    done.map_err(refusal)
}

pub fn refusal(error: windows_core::Error) -> Refusal {
    let code = error.code().0 as u32;
    // One of Windows itself, put in the shape of COM.
    if code >> 16 == 0x8007 {
        return std::io::Error::from_raw_os_error((code & 0xffff) as i32).into();
    }
    Refusal::Disk {
        what: error.message(),
    }
}

pub struct RecycleBin;

#[derive(Default)]
struct Seen {
    refused: bool,
    place: Option<String>,
}

#[implement(IFileOperationProgressSink)]
struct Sink(Rc<RefCell<Seen>>);

/// `TSF_DELETE_RECYCLE_IF_POSSIBLE`: without it the file would be gone for good.
const TO_THE_BIN: u32 = 0x80;

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Sink_Impl {
    fn StartOperations(&self) -> Done<()> {
        Ok(())
    }
    fn FinishOperations(&self, _: HRESULT) -> Done<()> {
        Ok(())
    }
    fn PreRenameItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Done<()> {
        Ok(())
    }
    fn PostRenameItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreMoveItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
    ) -> Done<()> {
        Ok(())
    }
    fn PostMoveItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreCopyItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
    ) -> Done<()> {
        Ok(())
    }
    fn PostCopyItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn PreDeleteItem(&self, flags: u32, _: Ref<'_, IShellItem>) -> Done<()> {
        if flags & TO_THE_BIN == 0 {
            self.0.borrow_mut().refused = true;
            return Err(E_ABORT.into());
        }
        Ok(())
    }
    fn PostDeleteItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: HRESULT,
        now: Ref<'_, IShellItem>,
    ) -> Done<()> {
        if let Some(now) = now.as_ref() {
            let mut seen = self.0.borrow_mut();
            // Only the first is what was asked for.
            if seen.place.is_none() {
                seen.place = unsafe {
                    let name = now.GetDisplayName(SIGDN_FILESYSPATH)?;
                    let text = name.to_string().ok();
                    CoTaskMemFree(Some(name.0.cast()));
                    text
                };
            }
        }
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Done<()> {
        Ok(())
    }
    fn PostNewItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: &PCWSTR,
        _: u32,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> Done<()> {
        Ok(())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> Done<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> Done<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> Done<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> Done<()> {
        Ok(())
    }
}

fn recycle(path: &str) -> Result<PathBuf, Refusal> {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let done = unsafe {
        (|| -> Done<bool> {
            let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
            let quiet = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT;
            let flags = FILEOPERATION_FLAGS(quiet.0 | FOF_WANTNUKEWARNING.0) | FOFX_RECYCLEONDELETE;
            work.SetOperationFlags(flags)?;
            let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
            let sink: IFileOperationProgressSink = Sink(seen.clone()).into();
            work.DeleteItem(&item, &sink)?;
            work.PerformOperations()?;
            Ok(work.GetAnyOperationsAborted()?.as_bool())
        })()
    };
    let seen = seen.borrow();
    if seen.refused {
        return Err(Refusal::NoRecycleBin);
    }
    let stopped = done.map_err(refusal)?;
    match &seen.place {
        Some(place) => Ok(place.into()),
        None if stopped => Err(Refusal::Busy),
        None => Err(Refusal::NoRecycleBin),
    }
}

impl Bin for RecycleBin {
    fn put(&self, path: &Path) -> Result<PathBuf, Refusal> {
        let path = path.to_str().ok_or(Refusal::BadPath)?.to_string();
        let drive: Vec<_> = path.encode_utf16().take(3).chain([0]).collect();
        // 3 is a drive that stays in the PC. Others have no bin.
        if unsafe { GetDriveTypeW(PCWSTR(drive.as_ptr())) } != 3 {
            return Err(Refusal::NoRecycleBin);
        }
        // The shell wants a thread of its own kind.
        let work = std::thread::spawn(move || unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(refusal)?;
            let done = recycle(&path);
            CoUninitialize();
            done
        });
        let failed = |_| Refusal::Disk {
            what: "the Recycle Bin did not answer".into(),
        };
        work.join().map_err(failed)?
    }

    fn take(&self, place: &Path, back: &Path) -> Result<(), Refusal> {
        let (Some(place), Some(back)) = (place.to_str(), back.to_str()) else {
            return Err(Refusal::BadPath);
        };
        if !Path::new(place).exists() {
            return Err(Refusal::NotKept);
        }
        rename(place, back)?;
        // `$R…` was the thing itself, `$I…` says where it came from.
        if let Some((folder, name)) = split(place)
            && let Some(rest) = name.strip_prefix("$R")
        {
            let _ = std::fs::remove_file(join(folder, &format!("$I{rest}")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The user's own Recycle Bin, with one small file that is taken out again.
    #[test]
    #[ignore = "uses the real Recycle Bin"]
    fn the_real_one_gives_back_what_it_took() {
        let dir = tempfile::tempdir().unwrap();
        let folder = std::fs::canonicalize(dir.path()).unwrap();
        let folder = PathBuf::from(folder.to_str().unwrap().trim_start_matches(r"\\?\"));
        let file = folder.join("noah-files test.txt");
        std::fs::write(&file, "a").unwrap();
        let place = RecycleBin.put(&file).unwrap();
        assert!(!file.exists() && place.exists(), "{place:?}");
        RecycleBin.take(&place, &file).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"a");
        assert!(!place.exists());
        assert_eq!(RecycleBin.take(&place, &file), Err(Refusal::NotKept));
    }
}
