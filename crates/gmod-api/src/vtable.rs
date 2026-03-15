//! Implements functions for accessing a C++ virtual method table.

use std::{ffi::c_void, marker::FnPtr};

/// Retrieves a virtual method pointer from a given C++ class pointer, assuming only one table exists.
///
/// # Safety
///
/// The caller must ensure that `class_ptr` is a valid pointer to a C++ class with virtual methods
/// and that `index` is a valid offset into the table.
pub unsafe fn get_virtual_method<F: FnPtr>(class_ptr: *const c_void, index: usize) -> F {
    let table = unsafe { *(class_ptr as *mut *mut *mut c_void) };
    let ptr = unsafe { table.add(index) };
    unsafe { *std::mem::transmute::<_, *mut F>(ptr) }
}

/// Invokes a virtual method on a C++ class instance. Assumes `self.inner` is a valid C++ class pointer.
#[macro_export]
macro_rules! call_virtual {
    ($self:expr, $i:expr, $fty:ty) => {
        unsafe {
            $crate::vtable::get_virtual_method::<$fty>($self.inner, $i)($self.inner)
        }
    };

    ($self:expr, $i:expr, $fty:ty, $($arg:expr),+) => {
        unsafe {
            $crate::vtable::get_virtual_method::<$fty>($self.inner, $i)($self.inner, $($arg),*)
        }
    };
}
