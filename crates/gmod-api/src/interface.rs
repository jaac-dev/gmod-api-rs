//! Implements functions for accessing the Source Engine's interface system.

use std::{
    ffi::{CString, c_char, c_int, c_void},
    mem::transmute,
};

/// Represents an error that can occur when accessing the interface system.
#[derive(Debug, thiserror::Error)]
pub enum InterfaceError {
    #[error("Module not found: {name}")]
    ModuleNotFound { name: String },
}

/// The function that creates an interface reference.
pub type InterfaceFactory = extern "C" fn(*const c_char, *mut c_int) -> *mut c_void;

/// Returns the interface factory function for the specified module.
///
/// # Safety
///
/// The specified module must be a valid Source Engine shared object that exports `CreateInterface`.
pub unsafe fn get_interface_factory<M: Into<String>>(
    module: M,
) -> Result<InterfaceFactory, InterfaceError> {
    let module = module.into();
    let module_c = CString::new(module.clone()).expect("Invalid module name");

    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
        use windows_strings::{PCSTR, s};

        let handle = unsafe {
            GetModuleHandleA(PCSTR(module_c.as_ptr() as *const u8))
                .expect("Failed to get module handle")
        };

        if handle.is_invalid() {
            Err(InterfaceError::ModuleNotFound { name: module })
        } else {
            let factory = unsafe {
                GetProcAddress(handle, s!("CreateInterface")).expect("Failed to get export")
            };
            Ok(unsafe { transmute(factory) })
        }
    }

    #[cfg(target_os = "linux")]
    {
        use libc::{RTLD_NOLOAD, dlopen, dlsym};

        let handle = dlopen(module_c.as_ptr(), RTLD_NOLOAD);
        if handle.is_null() {
            Err(InterfaceError::ModuleNotFound { name: module })
        } else {
            let factory = dlsym(handle, c"CreateInterface".as_ptr());
            Ok(transmute(factory))
        }
    }
}

/// Returns an interface for the given module and interface name.
///
/// # Safety
///
/// The specified module must be a valid Source Engine shared object that exports `CreateInterface`.
/// The specified interface must exist within the module.
pub unsafe fn get_interface<M: Into<String>, I: Into<String>>(
    module: M,
    interface: I,
) -> Result<*mut c_void, InterfaceError> {
    let interface = interface.into();
    let interface = CString::new(interface).expect("Invalid interface name");

    let factory = unsafe { get_interface_factory(module)? };
    Ok(factory(interface.as_ptr(), std::ptr::null_mut()))
}
