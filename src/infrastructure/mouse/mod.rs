pub mod enigo_adapter;
pub mod fallback;
#[cfg(target_os = "linux")]
pub mod linux_portal;
#[cfg(target_os = "linux")]
pub mod linux_uinput;
