//! VS Code installation path discovery.
//!
//! This module provides functionality to locate the VS Code installation
//! directory on Windows systems.

use std::path::PathBuf;

/// Locates the VS Code installation directory on Windows.
///
/// This function checks the `LOCALAPPDATA` environment variable to find
/// the standard VS Code installation path:
/// `LOCALAPPDATA\Programs\Microsoft VS Code`
///
/// # Returns
///
/// - `Some(PathBuf)` if VS Code is found at the expected location
/// - `None` if the OS is not Windows or VS Code is not installed
pub fn get_vs_code_path() -> Option<PathBuf> {
    // This tool currently only supports Windows
    if cfg!(not(target_os = "windows")) {
        println!("This tool is only supported on Windows.");
        return None;
    }

    // Resolve LOCALAPPDATA environment variable
    let local_app_data = std::env::var("LOCALAPPDATA").ok()?;
    let local_app_data_path = PathBuf::from(local_app_data);

    // Construct VS Code installation path
    let code_path = local_app_data_path
        .join("Programs")
        .join("Microsoft VS Code");

    // Verify the path exists
    if !code_path.exists() {
        return None;
    }

    Some(code_path)
}
