use gmod_api::{close, modules::lua_shared::LuaState, open};

#[open]
fn open(state: LuaState) {
    let lua = state.interface();

    lua.push_special(0);
    lua.get_field(-1, "print");
    lua.push_string("Hello, world!");
    lua.call(1, 0);
    lua.pop(1);
}

#[close]
fn close(state: LuaState) {}
