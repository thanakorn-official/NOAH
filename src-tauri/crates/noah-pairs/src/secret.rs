//! Keeps the key in a file so that only this user of this PC can read it.

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::{PCWSTR, Result};

use crate::key::Key;

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    }
}

/// `work` fills in memory that Windows allocates.
fn received(work: impl FnOnce(&mut CRYPT_INTEGER_BLOB) -> Result<()>) -> Option<Vec<u8>> {
    let mut out = CRYPT_INTEGER_BLOB::default();
    work(&mut out).ok()?;
    if out.pbData.is_null() {
        return None;
    }
    // SAFETY: Windows gave this many bytes, which are freed only afterwards.
    let bytes = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    unsafe { LocalFree(Some(HLOCAL(out.pbData.cast()))) };
    Some(bytes)
}

/// As hexadecimal digits.
pub fn seal(key: &Key) -> Option<String> {
    let text = key.text();
    let plain = blob(text.as_bytes());
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    let sealed = received(|out| unsafe {
        CryptProtectData(&plain, PCWSTR::null(), None, None, None, flags, out)
    });
    Some(hex(&sealed?))
}

/// `None` if another user or another PC has sealed it.
pub fn unseal(sealed: &str) -> Option<Key> {
    let sealed = unhex(sealed)?;
    let sealed = blob(&sealed);
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    let plain =
        received(|out| unsafe { CryptUnprotectData(&sealed, None, None, None, None, flags, out) });
    Key::parse(std::str::from_utf8(&plain?).ok()?)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.is_ascii() || !text.len().is_multiple_of(2) {
        return None;
    }
    let digits = text.as_bytes().chunks(2);
    let byte = |digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok();
    digits.map(byte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_key_can_be_read_again_but_not_seen() {
        let key = Key::random().unwrap();
        let sealed = seal(&key).unwrap();
        assert!(!sealed.contains(&hex(key.text().as_bytes())));
        assert_eq!(unseal(&sealed), Some(key));
        assert_eq!(unseal(&sealed[2..]), None);
        for nonsense in ["", "0", "zz", "ก", "00"] {
            assert_eq!(unseal(nonsense), None);
        }
        assert_eq!(unhex(&hex(&[0, 255, 16])), Some(vec![0, 255, 16]));
    }
}
