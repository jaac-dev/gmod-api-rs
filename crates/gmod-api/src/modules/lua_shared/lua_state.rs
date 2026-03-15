use crate::modules::lua_shared::LuaInterface;
use std::ffi::c_void;

#[repr(C)]
struct LuaStateRaw {
    #[cfg(target_pointer_width = "64")]
    _header: [u8; 92 + 22],

    #[cfg(target_pointer_width = "32")]
    _header: [u8; 48 + 22],

    interface: *mut c_void,
}

/// Wraps a Lua state object passed when Garry's Mod loads a binary module.
/// Internally, a pointer to the active [`LuaInterface`] exists on the object.
pub struct LuaState {
    inner: *mut LuaStateRaw,
}

impl LuaState {
    /// Constructs a [`LuaState`] from the given `raw` pointer.
    ///
    /// # Safety
    ///
    /// `raw` must point a `lua_State` object created by Garry's Mod.
    pub unsafe fn from_raw(raw: *mut c_void) -> Self {
        Self {
            inner: raw as *mut LuaStateRaw,
        }
    }

    /// Returns a new [`LuaInterface`] wrapper object.
    pub fn interface(&self) -> LuaInterface {
        unsafe { LuaInterface::from_raw((*self.inner).interface) }
    }
}
