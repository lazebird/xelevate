//! `xelevate` is a cross-platform library for privilege elevation with GUI support.
//! 
//! It provides tools to check for elevation and to relaunch processes with higher privileges
//! on both Windows and Linux.

pub mod debug;
pub mod auth;
pub use debug::log_debug;
pub use auth::request_password;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{elevate, is_elevated};

#[cfg(unix)]
mod linux;
#[cfg(unix)]
pub use linux::{elevate, is_elevated};

/// Common error type for elevation operations.
#[derive(Debug)]
pub enum ElevationError {
    /// The user cancelled the elevation request.
    Cancelled,
    /// The elevation process failed with an OS-specific error message.
    Failed(String),
}

impl std::fmt::Display for ElevationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ElevationError::Cancelled => write!(f, "Elevation cancelled by user"),
            ElevationError::Failed(msg) => write!(f, "Elevation failed: {}", msg),
        }
    }
}

impl std::error::Error for ElevationError {}
