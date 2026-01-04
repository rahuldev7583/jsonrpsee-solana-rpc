use anyhow::Ok;
use jsonrpsee::{RpcModule, server::ServerBuilder};

#[tokio::main]
pub async fn server(module: RpcModule<()>) -> anyhow::Result<()> {
    let server = ServerBuilder::default().build("127.0.0.1:4000").await?;

    let handle = server.start(module);

    println!("Server is running on 127.0.0.1:4000");

    handle.stopped().await;
    Ok(())
}
