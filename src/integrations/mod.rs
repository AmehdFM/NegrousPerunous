#[cfg(all(target_os = "android", feature = "client"))]
mod android;
#[cfg(not(target_os = "android"))]
mod desktop;
pub mod persistence;
#[cfg(all(target_os = "android", feature = "client"))]
pub use android::database_path;
#[cfg(not(target_os = "android"))]
pub use desktop::database_path;
#[cfg(feature = "client")]
pub mod audio;
