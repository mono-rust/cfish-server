use futures_util::StreamExt;
use std::io;
use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

async fn process_stream(
    stream: TcpStream,
) -> Result<tokio_tungstenite::WebSocketStream<TcpStream>, tokio_tungstenite::tungstenite::Error> {
    let handshake: Result<
        tokio_tungstenite::WebSocketStream<TcpStream>,
        tokio_tungstenite::tungstenite::Error,
    > = tokio_tungstenite::accept_async(stream).await;

    match handshake {
        Ok(handshake) => {
            println!("connection success: {:?}", handshake);
            Ok(handshake)
        }
        Err(err) => {
            println!("connection failed: {:?}", err);
            Err(err)
        }
    }
}

async fn read_socket(
    websocket: Result<WebSocketStream<TcpStream>, tokio_tungstenite::tungstenite::Error>,
) {
    match websocket {
        Ok(mut websocket) => loop {
            let message = websocket.next().await;

            match &message {
                Some(Ok(Message::Close(_))) => {
                    println!("connection closed");
                    break;
                }

                Some(Ok(message)) => {
                    println!("client message: {:?}", message);
                }

                Some(Err(err)) => {
                    println!("connection error {:?}", err);
                    break;
                }
                None => {
                    break;
                }
            }
        },
        Err(err) => {
            println!("stream error {:?}", err);
        }
    }
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9000").await?;

    loop {
        let (stream, client) = listener.accept().await?;

        println!("Handshake Requested");
        println!("client: {:?}", client);
        let websocket: Result<WebSocketStream<TcpStream>, tokio_tungstenite::tungstenite::Error> =
            process_stream(stream).await;

        tokio::spawn(read_socket(websocket));
    }
}
