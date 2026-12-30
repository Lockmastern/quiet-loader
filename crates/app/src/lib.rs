pub mod app;
pub mod audio;
mod checks;
#[cfg(all(feature = "glass", feature = "lite"))]
compile_error!("build glass with --no-default-features");

#[cfg(feature = "glass")]
pub mod glass;
mod friends;
mod hotkey;
pub mod ipc;
pub mod players;
mod remove;
pub mod settings;
pub mod themes;
pub mod ui;
pub mod update;
