#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use macos::read;

#[cfg(not(target_os = "macos"))]
pub fn read() -> Option<crate::system_permissions::domain::SystemPermissions> {
    None
}
