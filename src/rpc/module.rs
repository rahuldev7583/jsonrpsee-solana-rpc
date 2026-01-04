use anyhow::Ok;
use jsonrpsee::{RpcModule, types::Params};

use crate::rpc::methods::say_hello;

pub fn rpc_module() -> anyhow::Result<RpcModule<()>> {
    let mut module = RpcModule::new(());

    module.register_method("say_hello", |_params: Params, _ctx, _ext| say_hello())?;
    Ok(module)
}
