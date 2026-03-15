//! A library for interacting with the Garry's Mod's game via binary modules and server plugins.

#![feature(fn_ptr_trait)]

pub mod interface;
pub mod lua;
pub mod modules;
pub mod vtable;

pub use gmod_api_macros::*;

// Re-export mlua.
pub use mlua;
