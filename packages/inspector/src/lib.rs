//! Standalone GPUI native Editor Mode Inspector (`creo-inspector`).
// Action: mem_1ChsNosTLfPnoePjUn4KnC

#![forbid(unsafe_code)]

pub mod bank;
#[cfg(feature = "midi-io")]
pub mod gear_bridge;
pub mod hub;
pub mod luau;
pub mod protocol;
pub mod singleton;
pub mod theme_designer;
pub mod ui;
