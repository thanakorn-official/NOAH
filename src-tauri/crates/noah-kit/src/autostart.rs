//! Starting with Windows, for this user, through the Run key. The installer's uninstaller removes the
//! entry named after the product.

#[cfg(windows)]
mod windows {
    use std::io;
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn is_on(product: &str) -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(RUN, KEY_READ)
            .and_then(|run| run.get_value::<String, _>(product))
            .is_ok()
    }

    pub fn set(product: &str, on: bool) -> io::Result<()> {
        let (run, _) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey_with_flags(RUN, KEY_READ | KEY_SET_VALUE)?;
        if on {
            let exe = std::env::current_exe()?;
            run.set_value(
                product,
                &format!("\"{}\" {}", exe.display(), crate::HIDDEN_ARG),
            )
        } else {
            match run.delete_value(product) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            }
        }
    }
}

#[cfg(windows)]
pub use windows::{is_on, set};
