//! Finds the icon of an installed app.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{file, png};

/// Only a Mac keeps an app's icon where its program can be traced to it. The
/// browser view falls back to the logo of the tool or a plain icon.
#[cfg(not(target_os = "macos"))]
pub fn file(_program: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn png(_path: &str) -> Option<Vec<u8>> {
    None
}
