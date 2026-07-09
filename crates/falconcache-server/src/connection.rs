use anyhow::Result;
use falconcache_commands::ping;
use falconcache_storage::SharedStorage;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tracing::info;

pub async fn handle_client(
    mut socket: TcpStream,
    addr: std::net::SocketAddr,
    storage: SharedStorage,
) -> Result<()> {
    info!("Handling client {}", addr);

    let mut buffer = [0u8; 1024];

    loop {
        let bytes_read = socket.read(&mut buffer).await?;

        if bytes_read == 0 {
            info!("Client disconnected: {}", addr);
            break;
        }

        let message = String::from_utf8_lossy(&buffer[..bytes_read]);
        let command = message.trim();

        info!("Received from {}: {}", addr, command);

        let parts: Vec<&str> = command.split_whitespace().collect();

        if parts.is_empty() {
            socket.write_all(b"ERR empty command\n").await?;
            continue;
        }

        match parts[0].to_uppercase().as_str() {
            "PING" => {
                let response = ping::execute();
                socket.write_all(response.as_bytes()).await?;
            }

            "SET" => {
                if parts.len() != 3 {
                    socket.write_all(b"ERR usage: SET <key> <value>\n").await?;
                    continue;
                }

                let key = parts[1].to_string();
                let value = parts[2].to_string();

                {
                    let mut db = storage.write().unwrap();
                    db.set(key, value);
                }

                socket.write_all(b"OK\n").await?;
            }

            "GET" => {
                if parts.len() != 2 {
                    socket.write_all(b"ERR usage: GET <key>\n").await?;
                    continue;
                }

                let key = parts[1];

                let value = {
                    let db = storage.read().unwrap();
                    db.get(key).cloned()
                };

                match value {
                    Some(v) => {
                        socket.write_all(format!("{v}\n").as_bytes()).await?;
                    }
                    None => {
                        socket.write_all(b"(nil)\n").await?;
                    }
                }
            }

            "DEL" => {
                if parts.len() != 2 {
                    socket.write_all(b"ERR usage: DEL <key>\n").await?;
                    continue;
                }

                let key = parts[1];

                let deleted = {
                    let mut db = storage.write().unwrap();
                    db.delete(key)
                };

                if deleted {
                    socket.write_all(b"1\n").await?;
                } else {
                    socket.write_all(b"0\n").await?;
                }
            }

            _ => {
                socket.write_all(b"ERR unknown command\n").await?;
            }
        }
    }

    Ok(())
}
