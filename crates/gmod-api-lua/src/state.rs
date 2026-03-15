use std::sync::Arc;
use parking_lot::ReentrantMutex;

pub struct Lua {
    inner: Arc<ReentrantMutex<LuaInner>>
}

pub(crate) struct LuaInner {
}