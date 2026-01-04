use anyhow::Ok;
use jsonrpsee::{RpcModule, server::ServerBuilder};

#[tokio::main]
async fn main()-> anyhow::Result<()> {
    let module = RpcModule::new(());


    let server = ServerBuilder::default()
        .build("127.0.0.1:4000")
        .await?;

    let handle = server.start(module);

    println!("Server is running on 127.0.0.1:4000");

    handle.stopped().await;

    Ok(())
}
