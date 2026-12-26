//! Opening the window of a program.

use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(15);
const PAUSE: Duration = Duration::from_millis(200);

/// Opens a window with `build`. A program that starts right after it was stopped can find the old window's WebView2
/// still closing, which refuses a new one ("The requested resource is in use"), so a refusal is tried again for a
/// while before it counts. Anything else, such as a window that is open already, counts at once.
pub fn open<T>(build: impl FnMut() -> tauri::Result<T>) -> tauri::Result<T> {
    open_within(PATIENCE, build)
}

fn open_within<T>(
    patience: Duration,
    mut build: impl FnMut() -> tauri::Result<T>,
) -> tauri::Result<T> {
    let until = Instant::now() + patience;
    loop {
        match build() {
            Err(tauri::Error::Runtime(_)) if Instant::now() < until => std::thread::sleep(PAUSE),
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused() -> tauri::Error {
        tauri::Error::Runtime(tauri_runtime::Error::CreateWindow)
    }

    #[test]
    fn a_refusal_is_tried_again_and_nothing_else_is() {
        let mut tries = 0;
        let opened = open(|| {
            tries += 1;
            if tries < 3 { Err(refused()) } else { Ok(tries) }
        });
        assert_eq!(opened.unwrap(), 3);

        let mut tries = 0;
        let taken = open::<()>(|| {
            tries += 1;
            Err(tauri::Error::WindowLabelAlreadyExists("main".into()))
        });
        assert!(taken.is_err() && tries == 1);

        assert!(open_within::<()>(Duration::ZERO, || Err(refused())).is_err());
    }
}
