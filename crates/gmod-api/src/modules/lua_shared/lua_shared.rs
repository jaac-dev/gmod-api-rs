use crate::{
    interface::{InterfaceError, get_interface},
    modules::lua_shared::LUA_SHARED_MODULE,
    vtable::get_virtual_method,
};
use std::ffi::c_void;

pub const LUA_SHARED_INTERFACE: &str = "LUASHARED003";

type DumpStatsFn = extern "C" fn(*mut c_void);
type GetInterfaceFn = extern "C" fn(*mut c_void, u8);

pub struct LuaShared {
    inner: *mut c_void,
}

impl LuaShared {
    pub fn get() -> Result<Self, InterfaceError> {
        let ptr = unsafe { get_interface(LUA_SHARED_MODULE, LUA_SHARED_INTERFACE)? };
        Ok(Self { inner: ptr })
    }

    pub fn dump_stats(&self) {
        unsafe { get_virtual_method::<DumpStatsFn>(self.inner, 4)(self.inner) };
    }

    pub fn get_interface(&self, realm: u8) {
        unsafe { get_virtual_method::<GetInterfaceFn>(self.inner, 7)(self.inner, realm) };
    }
}
