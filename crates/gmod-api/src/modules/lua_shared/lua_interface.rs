use crate::call_virtual;
use std::ffi::{CStr, CString, c_void};

pub mod functions {
    use std::ffi::{c_char, c_void};

    pub type TopFn = unsafe extern "C" fn(*mut c_void) -> i32; // CLuaInterface::Top(void)
    pub type PushFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::Push(int)
    pub type PopFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::Pop(int)
    pub type GetTableFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetTable(int)
    pub type GetFieldFn = unsafe extern "C" fn(*mut c_void, i32, *const c_char); // CLuaInterface::GetField(int, char const*)
    pub type SetFieldFn = unsafe extern "C" fn(*mut c_void, i32, *const c_char); // CLuaInterface::SetField(int, char const*)
    pub type CreateTableFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::CreateTable(void)
    pub type SetTableFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::SetTable(int)
    pub type SetMetaTableFn = unsafe extern "C" fn(*mut c_void, i32) -> i32; // CLuaInterface::SetMetaTable(int)
    pub type GetMetaTableFn = unsafe extern "C" fn(*mut c_void, i32) -> i32; // CLuaInterface::GetMetaTable(int)
    pub type CallFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::Call(int, int)
    pub type PCallFn = unsafe extern "C" fn(*mut c_void, i32, i32, i32) -> bool; // CLuaInterface::PCall(int, int, int)
    pub type EqualFn = unsafe extern "C" fn(*mut c_void, i32, i32) -> bool; // CLuaInterface::Equal(int, int)
    pub type RawEqualFn = unsafe extern "C" fn(*mut c_void, i32, i32) -> bool; // CLuaInterface::RawEqual(int, int)
    pub type InsertFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::Insert(int)
    pub type RemoveFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::Remove(int)
    pub type NextFn = unsafe extern "C" fn(*mut c_void, i32) -> i32; // CLuaInterface::Next(int)
    pub type NewUserdataFn = unsafe extern "C" fn(*mut c_void, u32) -> *mut c_void; // CLuaInterface::NewUserdata(unsigned int)
    pub type ThrowErrorFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::ThrowError(char const*)
    pub type CheckTypeFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::CheckType(int, int)
    pub type ArgErrorFn = unsafe extern "C" fn(*mut c_void, i32, *const c_char); // CLuaInterface::ArgError(int, char const*)
    pub type RawGetFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::RawGet(int)
    pub type RawSetFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::RawSet(int)
    pub type GetStringFn = unsafe extern "C" fn(*mut c_void, i32, *mut u32) -> *const c_char; // CLuaInterface::GetString(int, unsigned int *)
    pub type GetNumberFn = unsafe extern "C" fn(*mut c_void, i32) -> f64; // CLuaInterface::GetNumber(int)
    pub type GetBoolFn = unsafe extern "C" fn(*mut c_void, i32) -> bool; // CLuaInterface::GetBool(int)
    pub type GetCFunctionFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void; // CLuaInterface::GetCFunction(int)
    pub type GetUserdataFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void; // CLuaInterface::GetUserdata(int)
    pub type PushNilFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::PushNil(void)
    pub type PushStringFn = unsafe extern "C" fn(*mut c_void, *const c_char, usize); // CLuaInterface::PushString(char const*, unsigned int)
    pub type PushNumberFn = unsafe extern "C" fn(*mut c_void, f64); // CLuaInterface::PushNumber(double)
    pub type PushBoolFn = unsafe extern "C" fn(*mut c_void, bool); // CLuaInterface::PushBool(bool)
    pub type PushCFunctionFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushCFunction(int (*)(lua_State *))
    pub type PushCClosureFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::PushCClosure(int (*)(lua_State *), int)
    pub type PushUserdataFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::PushUserdata(void *)
    pub type ReferenceCreateFn = unsafe extern "C" fn(*mut c_void) -> i32; // CLuaInterface::ReferenceCreate(void)
    pub type ReferenceFreeFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::ReferenceFree(int)
    pub type ReferencePushFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::ReferencePush(int)
    pub type PushSpecialFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushSpecial(int)
    pub type IsTypeFn = unsafe extern "C" fn(*mut c_void, i32, i32) -> bool; // CLuaInterface::IsType(int, int)
    pub type GetTypeFn = unsafe extern "C" fn(*mut c_void, i32) -> i32; // CLuaInterface::GetType(int)
    pub type GetTypeNameFn = unsafe extern "C" fn(*mut c_void, i32) -> *const c_char; // CLuaInterface::GetTypeName(int)
    pub type CreateMetaTableTypeFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32); // CLuaInterface::CreateMetaTableType(char const*, int)
    pub type CheckStringFn = unsafe extern "C" fn(*mut c_void, i32) -> bool; // CLuaInterface::CheckString(int)
    pub type CheckNumberFn = unsafe extern "C" fn(*mut c_void, i32) -> bool; // CLuaInterface::CheckNumber(int)
    pub type ObjLenFn = unsafe extern "C" fn(*mut c_void, i32) -> i32; // CLuaInterface::ObjLen(int)
    pub type GetAngleFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void; // CLuaInterface::GetAngle(int)
    pub type GetVectorFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void; // CLuaInterface::GetVector(int)
    pub type PushAngleFn = unsafe extern "C" fn(*mut c_void, *const c_void); // CLuaInterface::PushAngle(QAngle const&)
    pub type PushVectorFn = unsafe extern "C" fn(*mut c_void, *const c_void); // CLuaInterface::PushVector(Vector const&)
    pub type SetStateFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::SetState(lua_State *)
    pub type CreateMetaTableFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::CreateMetaTable(char const*)
    pub type PushMetaTableFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushMetaTable(int)
    pub type PushUserTypeFn = unsafe extern "C" fn(*mut c_void, *mut c_void, i32); // CLuaInterface::PushUserType(void *, int)
    pub type SetUserTypeFn = unsafe extern "C" fn(*mut c_void, i32, *mut c_void); // CLuaInterface::SetUserType(int, void *)
    pub type InitFn = unsafe extern "C" fn(*mut c_void, *mut c_void, bool); // CLuaInterface::Init(ILuaCallback *, bool)
    pub type ShutdownFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::Shutdown(void)
    pub type CycleFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::Cycle(void)
    pub type GlobalFn = unsafe extern "C" fn(*mut c_void) -> *mut c_void; // CLuaInterface::Global(void)
    pub type GetObjectFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void; // CLuaInterface::GetObject(int)
    pub type PushLuaObjectFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::PushLuaObject(ILuaObject *)
    pub type PushLuaFunctionFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::PushLuaFunction(int (*)(lua_State *))
    pub type LuaErrorFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32); // CLuaInterface::LuaError(char const*, int)
    pub type TypeErrorFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32); // CLuaInterface::TypeError(char const*, int)
    pub type CallInternalFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::CallInternal(int, int)
    pub type CallInternalNoReturnsFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::CallInternalNoReturns(int)
    pub type CallInternalGetBoolFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::CallInternalGetBool(int)
    pub type CallInternalGetStringFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::CallInternalGetString(int)
    pub type CallInternalGetFn = unsafe extern "C" fn(*mut c_void, i32, *mut c_void); // CLuaInterface::CallInternalGet(int, ILuaObject *)
    pub type NewGlobalTableFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::NewGlobalTable(char const*)
    pub type NewTemporaryObjectFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::NewTemporaryObject(void)
    pub type IsUserDataFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::isUserData(int)
    pub type GetMetaTableObjectFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32); // CLuaInterface::GetMetaTableObject(char const*, int)
    pub type GetMetaTableObject_1Fn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetMetaTableObject(int)
    pub type GetReturnFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetReturn(int)
    pub type IsServerFn = unsafe extern "C" fn(*mut c_void) -> bool; // CLuaInterface::IsServer(void)
    pub type IsClientFn = unsafe extern "C" fn(*mut c_void) -> bool; // CLuaInterface::IsClient(void)
    pub type IsMenuFn = unsafe extern "C" fn(*mut c_void) -> bool; // CLuaInterface::IsMenu(void)
    pub type DestroyObjectFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::DestroyObject(ILuaObject *)
    pub type CreateObjectFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::CreateObject(void)
    pub type SetMemberFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void); // CLuaInterface::SetMember(ILuaObject *, ILuaObject *, ILuaObject *)
    pub type GetNewTableFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::GetNewTable(void)
    pub type SetMember_1Fn = unsafe extern "C" fn(*mut c_void, *mut c_void, f32); // CLuaInterface::SetMember(ILuaObject *, float)
    pub type SetMember_2Fn = unsafe extern "C" fn(*mut c_void, *mut c_void, f32, *mut c_void); // CLuaInterface::SetMember(ILuaObject *, float, ILuaObject *)
    pub type SetMember_3Fn = unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char); // CLuaInterface::SetMember(ILuaObject *, char const*)
    pub type SetMember_4Fn =
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char, *mut c_void); // CLuaInterface::SetMember(ILuaObject *, char const*, ILuaObject *)
    pub type SetTypeFn = unsafe extern "C" fn(*mut c_void, u8); // CLuaInterface::SetType(unsigned char)
    pub type PushLongFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushLong(long)
    pub type GetFlagsFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetFlags(int)
    pub type FindOnObjectsMetaTableFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::FindOnObjectsMetaTable(int, int)
    pub type FindObjectOnTableFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::FindObjectOnTable(int, int)
    pub type SetMemberFastFn = unsafe extern "C" fn(*mut c_void, *mut c_void, i32, i32); // CLuaInterface::SetMemberFast(ILuaObject *, int, int)
    pub type RunStringFn =
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, *const c_char, bool, bool); // CLuaInterface::RunString(char const*, char const*, char const*, bool, bool)
    pub type IsEqualFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void); // CLuaInterface::IsEqual(ILuaObject *, ILuaObject *)
    pub type ErrorFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::Error(char const*)
    pub type GetStringOrErrorFn = unsafe extern "C" fn(*mut c_void, i32) -> *mut c_char; // CLuaInterface::GetStringOrError(int)
    pub type RunLuaModuleFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::RunLuaModule(char const*)
    pub type FindAndRunScriptFn =
        unsafe extern "C" fn(*mut c_void, *const c_char, bool, bool, *const c_char, bool); // CLuaInterface::FindAndRunScript(char const*, bool, bool, char const*, bool)
    pub type SetPathIDFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::SetPathID(char const*)
    pub type GetPathIDFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::GetPathID(void)
    pub type ErrorNoHaltFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::ErrorNoHalt(char const*, ...)
    pub type MsgFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::Msg(char const*, ...)
    pub type PushPathFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::PushPath(char const*)
    pub type PopPathFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::PopPath(void)
    pub type GetPathFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::GetPath(void)
    pub type GetColorFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetColor(int)
    pub type PushColorFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushColor(Color)
    pub type GetStackFn = unsafe extern "C" fn(*mut c_void, i32, *mut c_void); // CLuaInterface::GetStack(int, void *)
    pub type GetInfoFn = unsafe extern "C" fn(*mut c_void, *const c_char, *mut c_void); // CLuaInterface::GetInfo(char const*, void *)
    pub type GetLocalFn = unsafe extern "C" fn(*mut c_void, *mut c_void, i32); // CLuaInterface::GetLocal(void *, int)
    pub type GetUpvalueFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::GetUpvalue(int, int)
    pub type RunStringExFn = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_char,
        *const c_char,
        bool,
        bool,
        bool,
        bool,
    ); // CLuaInterface::RunStringEx(char const*, char const*, char const*, bool, bool, bool, bool)
    pub type GetDataStringFn = unsafe extern "C" fn(*mut c_void, i32, *mut *mut c_void); // CLuaInterface::GetDataString(int, void **)
    pub type ErrorFromLuaFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::ErrorFromLua(char const*, ...)
    pub type GetCurrentLocationFn = unsafe extern "C" fn(*mut c_void); // CLuaInterface::GetCurrentLocation(void)
    pub type MsgColourFn = unsafe extern "C" fn(*mut c_void, *const c_void, *const c_char); // CLuaInterface::MsgColour(Color const&, char const*, ...)
    pub type GetCurrentFileFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::GetCurrentFile(std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>> &)
    pub type CompileStringFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void); // CLuaInterface::CompileString(Bootil::Buffer &, std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>> const&)
    pub type CallFunctionProtectedFn = unsafe extern "C" fn(*mut c_void, i32, i32, bool); // CLuaInterface::CallFunctionProtected(int, int, bool)
    pub type RequireFn = unsafe extern "C" fn(*mut c_void, *const c_char); // CLuaInterface::Require(char const*)
    pub type GetActualTypeNameFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetActualTypeName(int)
    pub type PreCreateTableFn = unsafe extern "C" fn(*mut c_void, i32, i32); // CLuaInterface::PreCreateTable(int, int)
    pub type PushPooledStringFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::PushPooledString(int)
    pub type GetPooledStringFn = unsafe extern "C" fn(*mut c_void, i32); // CLuaInterface::GetPooledString(int)
    pub type AddThreadedCallFn = unsafe extern "C" fn(*mut c_void, *mut c_void); // CLuaInterface::AddThreadedCall(ILuaThreadedCall *)
    pub type AppendStackTraceFn = unsafe extern "C" fn(*mut c_void, *const c_char, u32); // CLuaInterface::AppendStackTrace(char *, unsigned long)
    pub type CreateConVarFn =
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, *const c_char, i32); // CLuaInterface::CreateConVar(char const*, char const*, char const*, int)
    pub type CreateConCommandFn = unsafe extern "C" fn(
        *mut c_void,
        *const c_char,
        *const c_char,
        i32,
        *mut c_void,
        *mut c_void,
    ); // CLuaInterface::CreateConCommand(char const*, char const*, int, void (*)(CCommand const&), int (*)(char const*, char (*)[128]))
    pub type CheckStringOptFn = unsafe extern "C" fn(*mut c_void, i32, *const c_char); // CLuaInterface::CheckStringOpt(int, char const*)
    pub type CheckNumberOptFn = unsafe extern "C" fn(*mut c_void, i32, f64); // CLuaInterface::CheckNumberOpt(int, double)
    pub type RegisterMetaTableFn = unsafe extern "C" fn(*mut c_void, *const c_char, *mut c_void); // CLuaInterface::RegisterMetaTable(char const*, ILuaObject *)
}

use functions::*;

pub struct LuaInterface {
    inner: *mut c_void,
}

impl LuaInterface {
    pub unsafe fn from_raw(inner: *mut c_void) -> Self {
        Self { inner }
    }

    pub fn inner(&self) -> *mut c_void {
        self.inner
    }

    pub fn top(&self) -> i32 {
        call_virtual!(self, 0, TopFn)
    }

    pub fn push(&self, index: i32) {
        call_virtual!(self, 1, PushFn, index)
    }

    pub fn pop(&self, count: i32) {
        call_virtual!(self, 2, PopFn, count)
    }

    pub fn get_table(&self, index: i32) {
        call_virtual!(self, 3, GetTableFn, index)
    }

    pub fn get_field<N: Into<String>>(&self, index: i32, name: N) {
        let name = name.into();
        let name = CString::new(name).expect("name is invalid");
        call_virtual!(self, 4, GetFieldFn, index, name.as_ptr())
    }

    pub fn set_field<N: Into<String>>(&self, index: i32, name: N) {
        let name = name.into();
        let name = CString::new(name).expect("name is invalid");
        call_virtual!(self, 5, SetFieldFn, index, name.as_ptr())
    }

    pub fn create_table(&self) {
        call_virtual!(self, 6, CreateTableFn)
    }

    pub fn set_table(&self, index: i32) {
        call_virtual!(self, 7, SetTableFn, index)
    }

    pub fn set_meta_table(&self, index: i32) -> i32 {
        call_virtual!(self, 8, SetMetaTableFn, index)
    }

    pub fn get_meta_table(&self, index: i32) -> i32 {
        call_virtual!(self, 9, GetMetaTableFn, index)
    }

    pub fn call(&self, n_args: i32, n_results: i32) {
        call_virtual!(self, 10, CallFn, n_args, n_results)
    }

    pub fn pcall(&self, n_args: i32, n_results: i32, handler: i32) -> bool {
        call_virtual!(self, 11, PCallFn, n_args, n_results, handler)
    }

    pub fn equal(&self, a_index: i32, b_index: i32) -> bool {
        call_virtual!(self, 12, EqualFn, a_index, b_index)
    }

    pub fn raw_equal(&self, a_index: i32, b_index: i32) -> bool {
        call_virtual!(self, 13, RawEqualFn, a_index, b_index)
    }

    pub fn insert(&self, index: i32) {
        call_virtual!(self, 14, InsertFn, index)
    }

    pub fn remove(&self, index: i32) {
        call_virtual!(self, 15, RemoveFn, index)
    }

    pub fn next(&self, index: i32) -> i32 {
        call_virtual!(self, 16, NextFn, index)
    }

    pub fn new_user_data(&self, size: u32) -> *mut c_void {
        call_virtual!(self, 17, NewUserdataFn, size)
    }

    pub fn throw_error<M: Into<String>>(&self, message: M) {
        let message = message.into();
        let message = CString::new(message).expect("message is invalid");
        call_virtual!(self, 18, ThrowErrorFn, message.as_ptr())
    }

    pub fn check_type(&self, index: i32, typ: i32) {
        call_virtual!(self, 19, CheckTypeFn, index, typ)
    }

    pub fn arg_error<M: Into<String>>(&self, index: i32, message: M) {
        let message = message.into();
        let message = CString::new(message).expect("message is invalid");
        call_virtual!(self, 20, ArgErrorFn, index, message.as_ptr())
    }

    pub fn raw_get(&self, index: i32) {
        call_virtual!(self, 21, RawGetFn, index)
    }

    pub fn raw_set(&self, index: i32) {
        call_virtual!(self, 22, RawSetFn, index)
    }

    pub fn get_string(&self, index: i32) -> CString {
        let mut size = 0u32;
        let string = call_virtual!(self, 23, GetStringFn, index, &mut size as *mut u32);
        unsafe { CStr::from_ptr(string).to_owned() }
    }

    pub fn get_number(&self, index: i32) -> f64 {
        call_virtual!(self, 24, GetNumberFn, index)
    }

    pub fn get_bool(&self, index: i32) -> bool {
        call_virtual!(self, 25, GetBoolFn, index)
    }

    pub fn get_c_function(&self, index: i32) -> *mut c_void {
        call_virtual!(self, 26, GetCFunctionFn, index)
    }

    pub fn get_user_data(&self, index: i32) -> *mut c_void {
        call_virtual!(self, 27, GetUserdataFn, index)
    }

    pub fn push_nil(&self) {
        call_virtual!(self, 28, PushNilFn)
    }

    pub fn push_string<S: Into<String>>(&self, string: S) {
        let string = string.into();
        let len = string.len();
        let string = CString::new(string).expect("string is invalid");
        call_virtual!(self, 29, PushStringFn, string.as_ptr(), len)
    }

    pub fn push_number(&self, number: f64) {
        call_virtual!(self, 30, PushNumberFn, number)
    }

    pub fn push_bool(&self, boolean: bool) {
        call_virtual!(self, 31, PushBoolFn, boolean)
    }

    pub fn reference_create(&self) -> i32 {
        call_virtual!(self, 35, ReferenceCreateFn)
    }

    pub fn reference_free(&self, index: i32) {
        call_virtual!(self, 36, ReferenceFreeFn, index)
    }

    pub fn reference_push(&self, index: i32) {
        call_virtual!(self, 37, ReferencePushFn, index)
    }

    pub fn push_special(&self, typ: i32) {
        call_virtual!(self, 38, PushSpecialFn, typ)
    }

    pub fn is_type(&self, index: i32, typ: i32) -> bool {
        call_virtual!(self, 39, IsTypeFn, index, typ)
    }

    pub fn get_type(&self, index: i32) -> i32 {
        call_virtual!(self, 40, GetTypeFn, index)
    }

    pub fn get_type_name(&self, index: i32) -> CString {
        let string = call_virtual!(self, 41, GetTypeNameFn, index);
        unsafe { CStr::from_ptr(string).to_owned() }
    }

    pub fn create_meta_table_type<N: Into<String>>(&self, name: N, typ: i32) {
        let name = name.into();
        let name = CString::new(name).expect("name is invalid");
        call_virtual!(self, 42, CreateMetaTableTypeFn, name.as_ptr(), typ)
    }

    pub fn check_string(&self, index: i32) -> bool {
        call_virtual!(self, 43, CheckStringFn, index)
    }

    pub fn check_number(&self, index: i32) -> bool {
        call_virtual!(self, 44, CheckNumberFn, index)
    }

    pub fn obj_len(&self, index: i32) -> i32 {
        call_virtual!(self, 45, ObjLenFn, index)
    }

    pub fn get_angle(&self, index: i32) -> *mut c_void {
        call_virtual!(self, 46, GetAngleFn, index)
    }

    pub fn get_vector(&self, index: i32) -> *mut c_void {
        call_virtual!(self, 47, GetVectorFn, index)
    }

    pub fn push_angle(&self, angle: *mut c_void) {
        call_virtual!(self, 48, PushAngleFn, angle)
    }

    pub fn push_vector(&self, vector: *mut c_void) {
        call_virtual!(self, 49, PushVectorFn, vector)
    }
}
