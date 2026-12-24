//! What every NOAH program shares, so each one can also live without NOAH: it updates itself, starts
//! with Windows and keeps its settings the same way.

pub mod autostart;
pub mod files;
pub mod selfupdate;

/// Passed by Windows at sign-in and by installers after a quiet update: start without a window.
pub const HIDDEN_ARG: &str = "--hidden";
