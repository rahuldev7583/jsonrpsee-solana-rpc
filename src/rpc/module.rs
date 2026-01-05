use anyhow::Ok;
use jsonrpsee::{RpcModule, types::Params};

use crate::rpc::methods::{
    get_block_height, get_health, get_slot, get_version, say_hello, say_hello_with_params,
};

pub fn rpc_module() -> anyhow::Result<RpcModule<()>> {
    let mut module = RpcModule::new(());

    module.register_method("say_hello", |_params: Params, _ctx, _ext| say_hello())?;

    module.register_method("say_hello_with_params", |params: Params, _ctx, _ext| {
        say_hello_with_params(params)
    })?;

    module.register_method("get_health", |_params: Params, _ctx, _ext| get_health())?;
    module.register_method("get_version", |_params: Params, _ctx, _ext| get_version())?;
    module.register_method("get_slot", |_params: Params, _ctx, _ext| get_slot())?;
    module.register_method("get_block_height", |_params: Params, _ctx, _ext| {
        get_block_height()
    })?;

    Ok(module)
}
