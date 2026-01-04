use anyhow::Ok;
use jsonrpsee::{RpcModule, server::ServerBuilder, types::Params};

use crate::rpc::{module::rpc_module, server::server};
pub mod rpc;

fn main() -> anyhow::Result<()> {
    //let mut module = RpcModule::new(());

    //module.register_method(
    //    "say_hello",
    //    |_params: Params, _ctx, _ext| "Hello from jsonrpsee!",
    //)?;

    //let server = ServerBuilder::default().build("127.0.0.1:4000").await?;

    //let handle = server.start(module);

    //println!("Server is running on 127.0.0.1:4000");

    //handle.stopped().await;

    //Ok(())

    let module = rpc_module()?;

    server(module)
}
