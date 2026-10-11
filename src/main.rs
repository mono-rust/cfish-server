use futures_util::StreamExt;
use std::collections::HashMap;
use std::io;
use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;
mod global;
mod player;
use crate::global::Position;
use crate::player::PlayerData;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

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
    shared: Arc<Mutex<HashMap<Uuid, PlayerData>>>,
    player_id: Uuid,
    player: PlayerData,
) {
    guard(shared.clone(), player_id, player).await;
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
                    let players = shared.lock().await;
                    println!("{:?}", players);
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

async fn guard(shared: Arc<Mutex<HashMap<Uuid, PlayerData>>>, player_id: Uuid, player: PlayerData) {
    let mut guard = shared.lock().await;
    guard.insert(player_id, player);
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9000").await?;

    let shared: Arc<Mutex<HashMap<Uuid, PlayerData>>> = Arc::new(Mutex::new(HashMap::new()));

    let mut player_count = 0;
    loop {
        player_count += 1;
        let player_id = Uuid::new_v4();

        let (stream, client) = listener.accept().await?;

        println!("Handshake Requested");
        println!("client: {:?}", client);
        let websocket: Result<WebSocketStream<TcpStream>, tokio_tungstenite::tungstenite::Error> =
            process_stream(stream).await;

        let player = PlayerData {
            player_id: player_id.to_string(),
            player_name: format!("player_{player_count}"),
            position: Position { x: 0, y: 0 },
        };

        tokio::spawn(read_socket(websocket, shared.clone(), player_id, player));
    }
}
