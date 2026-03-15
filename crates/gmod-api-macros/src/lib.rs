//! Implements macros for creating Garry's Mod binary modules and server plugins.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{ItemFn, parse_macro_input};

fn impl_macro(item: TokenStream, name: proc_macro2::Ident) -> TokenStream {
    let item = parse_macro_input!(item as ItemFn);

    let fn_block = &item.block;
    let fn_attrs = &item.attrs;

    let param_name = match item.sig.inputs.first() {
        Some(syn::FnArg::Typed(pat_type)) => &pat_type.pat,
        _ => {
            return syn::Error::new_spanned(&item.sig, "expected one parameter")
                .to_compile_error()
                .into();
        }
    };

    let expanded = quote! {
        #(#fn_attrs)*
        #[unsafe(no_mangle)]
        pub extern "C" fn #name(state: *mut std::ffi::c_void) -> i32 {
            let #param_name = unsafe { ::gmod_api::lua_shared::LuaState::from_raw(state) };
            #fn_block
            0
        }
    };

    TokenStream::from(expanded)
}

/// Implements the `gmod13_open` exported function, which acts as the entrypoint for Garry's Mod binary modules.
/// The `*mut lua_State` is wrapped with a `LuaState` to provide a safe interface for interacting with Lua.
#[proc_macro_attribute]
pub fn open(_attr: TokenStream, item: TokenStream) -> TokenStream {
    impl_macro(item, format_ident!("gmod13_open"))
}

/// Implements the `gmod13_close` exported function, which acts as the shutdown routine for Garry's Mod binary modules.
/// The `*mut lua_State` is wrapped with a `LuaState` to provide a safe interface for interacting with Lua.
#[proc_macro_attribute]
pub fn close(_attr: TokenStream, item: TokenStream) -> TokenStream {
    impl_macro(item, format_ident!("gmod13_close"))
}
