//! Finds Mono processes and loads a managed assembly into one. Contains no GUI code.
pub mod exports;
pub mod inject;
pub mod process;
pub mod stub;

pub use inject::{inject, InjectError, Request};
pub use process::{scan, Access, MonoProcess};
