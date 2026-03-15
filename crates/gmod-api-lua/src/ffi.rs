//! FFI bindings for the Lua runtime provided by Garry's Mod.

use std::{
    ffi::CStr,
    marker::{PhantomData, PhantomPinned},
    os::raw::{c_char, c_double, c_int, c_uchar, c_uint, c_void},
    ptr,
};

pub const LUAI_MAXSTACK: c_int = 1000000;
pub const LUA_REGISTRYINDEX: c_int = -LUAI_MAXSTACK - 1000;

pub const LUA_OK: c_int = 0;
pub const LUA_YIELD: c_int = 1;
pub const LUA_ERRRUN: c_int = 2;
pub const LUA_ERRSYNTAX: c_int = 3;
pub const LUA_ERRMEM: c_int = 4;
pub const LUA_ERRGCMM: c_int = 5;
pub const LUA_ERRERR: c_int = 6;

pub const LUA_TNONE: c_int = -1;

pub const LUA_TNIL: c_int = 0;
pub const LUA_TBOOLEAN: c_int = 1;
pub const LUA_TLIGHTUSERDATA: c_int = 2;
pub const LUA_TNUMBER: c_int = 3;
pub const LUA_TSTRING: c_int = 4;
pub const LUA_TTABLE: c_int = 5;
pub const LUA_TFUNCTION: c_int = 6;
pub const LUA_TUSERDATA: c_int = 7;
pub const LUA_TTHREAD: c_int = 8;

pub const LUA_NUMTAGS: c_int = 9;

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct lua_State {
    _data: [u8; 0],
    _marker: PhantomData<(*mut u8, PhantomPinned)>,
}

pub type CFunction = unsafe extern "C-unwind" fn(*mut lua_State) -> i32;

#[link(name = "lua_shared")]
unsafe extern "C" {
    fn luaL_addlstring();
    fn luaL_addstring();
    fn luaL_addvalue();
    fn luaL_argerror();
    fn luaL_buffinit();
    fn luaL_callmeta();
    fn luaL_checkany();
    fn luaL_checkinteger();
    fn luaL_checklstring();
    fn luaL_checknumber();
    fn luaL_checkoption();
    fn luaL_checkstack();
    fn luaL_checktype();
    fn luaL_checkudata();
    fn luaL_error();
    fn luaL_execresult();
    fn luaL_fileresult();
    fn luaL_findtable();
    fn luaL_getmetafield();
    fn luaL_gsub();
    fn luaL_loadbuffer();
    fn luaL_loadbufferx();
    fn luaL_loadfile();
    fn luaL_loadfilex();
    fn luaL_loadstring();
    fn luaL_newmetatable();
    fn luaL_newmetatable_type();
    fn luaL_newstate();
    fn luaL_openlib();
    fn luaL_openlibs();
    fn luaL_optinteger();
    fn luaL_optlstring();
    fn luaL_optnumber();
    fn luaL_prepbuffer();
    fn luaL_pushmodule();
    fn luaL_pushresult();
    fn luaL_ref();
    fn luaL_register();
    fn luaL_setfuncs();
    fn luaL_setmetatable();
    fn luaL_testudata();
    fn luaL_traceback();
    fn luaL_typerror();
    fn luaL_unref();
    fn luaL_where();
    fn lua_atpanic();
    fn lua_call();
    fn lua_checkstack();
    fn lua_close();
    fn lua_concat();
    fn lua_copy();
    fn lua_cpcall();
    fn lua_createtable();
    fn lua_dump();
    fn lua_equal();
    fn lua_error();
    fn lua_gc();
    fn lua_getallocf();
    fn lua_getfenv();
    fn lua_getfield();
    fn lua_gethook();
    fn lua_gethookcount();
    fn lua_gethookmask();
    fn lua_getinfo();
    fn lua_getlocal();
    fn lua_getmetatable();
    fn lua_getstack();
    fn lua_gettable();
    fn lua_gettop();
    fn lua_getupvalue();
    fn lua_insert();
    fn lua_iscfunction();
    fn lua_isnumber();
    fn lua_isstring();
    fn lua_isuserdata();
    fn lua_isyieldable();
    fn lua_lessthan();
    fn lua_load();
    fn lua_loadx();
    fn lua_newstate();
    fn lua_newthread();
    fn lua_newuserdata();
    fn lua_next();
    fn lua_objlen();
    fn lua_pcall();
    fn lua_pushboolean();
    fn lua_pushcclosure();
    fn lua_pushfstring();
    fn lua_pushinteger();
    fn lua_pushlightuserdata();
    fn lua_pushlstring();
    fn lua_pushnil();
    fn lua_pushnumber();
    fn lua_pushstring();
    fn lua_pushthread();
    fn lua_pushvalue();
    fn lua_pushvfstring();
    fn lua_rawequal();
    fn lua_rawget();
    fn lua_rawgeti();
    fn lua_rawset();
    fn lua_rawseti();
    fn lua_remove();
    fn lua_replace();
    fn lua_resume_real();
    fn lua_setallocf();
    fn lua_setfenv();
    fn lua_setfield();
    fn lua_sethook();
    fn lua_setlocal();
    fn lua_setmetatable();
    fn lua_settable();
    fn lua_settop();
    fn lua_setupvalue();
    fn lua_status();
    fn lua_toboolean();
    fn lua_tocfunction();
    fn lua_tointeger();
    fn lua_tointegerx();
    fn lua_tolstring();
    fn lua_tonumber();
    fn lua_tonumberx();
    fn lua_topointer();
    fn lua_tothread();
    fn lua_touserdata();
    fn lua_type();
    fn lua_typename();
    fn lua_upvalueid();
    fn lua_upvaluejoin();
    fn lua_version();
    fn lua_xmove();
    fn lua_yield();
}
