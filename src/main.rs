use std::io;
use tokio::net::TcpListener;
use tokio::net::TcpStream;

async fn process_stream(
    stream: &mut TcpStream,
) -> Result<tokio_tungstenite::WebSocketStream<&mut TcpStream>, tokio_tungstenite::tungstenite::Error>
{
    let result: Result<
        tokio_tungstenite::WebSocketStream<&mut TcpStream>,
        tokio_tungstenite::tungstenite::Error,
    > = tokio_tungstenite::accept_async(stream).await;
    match result {
        Ok(res) => Ok(res),
        Err(err) => {
            print!("Handshake Failed: {:?}", err);
            return Err(err);
        }
    }
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9000").await?;
    const MAX_RETRY: i32 = 5;
    let mut retry_count: i32 = 0;

    loop {
        let (mut stream, client) = listener.accept().await?;

        println!("Handshake Requested");
        println!("client: {:?}", client);

        let handshake = process_stream(&mut stream).await;

        match handshake {
            Ok(res) => {
                println!("connection sucess: {:?}", res)
            }
            Err(err) => {
                while retry_count != MAX_RETRY {
                    retry_count += 1;

                    let retry_handshake = process_stream(&mut stream).await;
                    match retry_handshake {
                        Ok(res) => {
                            println!("connection sucess: {:?}", res);
                            break;
                        }
                        Err(_err) => {
                            println!("retry count: {:?}/{:?}", retry_count, MAX_RETRY);
                        }
                    }
                    println!("connection failed: {:?}", err)
                }
                retry_count = 0;
            }
        };
    }
}
