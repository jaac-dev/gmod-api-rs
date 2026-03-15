//! Implements the API bindings for the `lua_shared` module.

/// Contains the `CLuaShared` class API binding alongside function pointer types.
pub mod lua_shared;

/// Contains the `CLuaInterface` class API binding alongside function pointer types.
pub mod lua_interface;

/// Contains a binding for the modified `lua_State` struct.
pub mod lua_state;

pub use lua_interface::LuaInterface;
pub use lua_shared::LuaShared;
pub use lua_state::LuaState;

/// The name of the shared library on Unix-like systems.
pub const LUA_SHARED_MODULE_UNIX: &str = "lua_shared.so";

/// The name of the shared library on Windows systems.
pub const LUA_SHARED_MODULE_WINDOWS: &str = "lua_shared.dll";

/// Platform-specific name of the shared library.
pub const LUA_SHARED_MODULE: &str = if cfg!(target_os = "windows") {
    LUA_SHARED_MODULE_WINDOWS
} else {
    LUA_SHARED_MODULE_UNIX
};
