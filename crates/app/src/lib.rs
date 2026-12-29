pub mod app;
pub mod audio;
#[cfg(all(feature = "glass", feature = "lite"))]
compile_error!("build glass with --no-default-features");

#[cfg(feature = "glass")]
pub mod glass;
mod hotkey;
pub mod ipc;
mod remove;
pub mod settings;
pub mod themes;
pub mod ui;
