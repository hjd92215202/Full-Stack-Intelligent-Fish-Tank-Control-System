use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use anyhow::Result;
use tracing::{info, error};
use bytes::BytesMut;

const BUFFER_SIZE: usize = 8192;

pub async fn relay_tcp(mut client: TcpStream, mut server: TcpStream) -> Result<()> {
    let (mut client_read, mut client_write) = client.split();
    let (mut server_read, mut server_write) = server.split();

    let client_to_server = async {
        let mut buf = BytesMut::with_capacity(BUFFER_SIZE);
        loop {
            buf.clear();
            let n = client_read.read_buf(&mut buf).await?;
            if n == 0 {
                break;
            }
            server_write.write_all(&buf[..n]).await?;
        }
        Ok::<(), std::io::Error>(())
    };

    let server_to_client = async {
        let mut buf = BytesMut::with_capacity(BUFFER_SIZE);
        loop {
            buf.clear();
            let n = server_read.read_buf(&mut buf).await?;
            if n == 0 {
                break;
            }
            client_write.write_all(&buf[..n]).await?;
        }
        Ok::<(), std::io::Error>(())
    };

    tokio::select! {
        res1 = client_to_server => {
            if let Err(e) = res1 {
                error!("Client to server relay error: {}", e);
            }
        }
        res2 = server_to_client => {
            if let Err(e) = res2 {
                error!("Server to client relay error: {}", e);
            }
        }
    }

    Ok(())
}
