//! What every NOAH program shares, so each one can also live without NOAH: it updates itself, starts
//! with Windows, keeps its settings and lives in the tray the same way.

#[cfg(all(windows, feature = "programs"))]
pub mod apps;
pub mod autostart;
#[cfg(windows)]
pub mod badge;
pub mod card;
pub mod files;
pub mod selfupdate;
#[cfg(windows)]
pub mod together;
pub mod window;
#[cfg(all(windows, feature = "programs"))]
pub mod windows_open;

/// Who made these programs. Every one of them carries it, whatever name a copy is given.
pub const CREDIT: &str = "(c) 2026 Thanakorn Ruenayu, https://github.com/thanakorn-official";

/// Passed by Windows at sign-in and by installers after a quiet update: start without a window.
pub const HIDDEN_ARG: &str = "--hidden";
