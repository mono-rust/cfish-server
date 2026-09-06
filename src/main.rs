use std::io;
use tokio::net::TcpListener;
use tokio::net::TcpStream;

async fn process_stream(
    stream: TcpStream,
) ->  Result<
        tokio_tungstenite::WebSocketStream<TcpStream>,
        tokio_tungstenite::tungstenite::Error,
    > {
      let handshake: Result<
        tokio_tungstenite::WebSocketStream<TcpStream>,
        tokio_tungstenite::tungstenite::Error,
    > = tokio_tungstenite::accept_async(stream).await;

    match handshake {
            Ok(res) => {
                println!("connection success: {:?}", res);
                Ok(res)
            }
            Err(err) => {
               println!("connection failed: {:?}", err);
               Err(err)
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

    

      tokio::spawn( process_stream(stream));

    }
}
