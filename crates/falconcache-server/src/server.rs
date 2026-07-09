use crate::connection::handle_client;
use anyhow::Result;
use falconcache_storage::Storage;
use tokio::net::TcpListener;
use tracing::{error, info};

pub async fn run() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:6379").await?;

    let storage = Storage::shared();

    info!("🚀 FalconCache server started");
    info!("Listening on 127.0.0.1:6379");

    loop {
        match listener.accept().await {
            Ok((socket, addr)) => {
                info!("Client connected: {}", addr);

                let client_storage = storage.clone();

                tokio::spawn(async move {
                    if let Err(err) = handle_client(socket, addr, client_storage).await {
                        error!("{}: {}", addr, err);
                    }
                });
            }

            Err(err) => {
                error!("Failed to accept connection: {}", err);
            }
        }
    }
}
