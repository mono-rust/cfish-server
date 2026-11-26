mod client_message;
mod global;
mod player;

use futures_util::SinkExt;
use futures_util::StreamExt;
use std::collections::HashMap;
use std::f64::consts::FRAC_1_SQRT_2;
use std::io;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::sync::broadcast;
use tokio::sync::broadcast::Sender;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;
use uuid::Uuid;

use crate::client_message::ClientMessage;
use crate::global::Position;
use crate::player::PlayerData;
use crate::player::action_enums;
use crate::player::broadcast_position::BroadcastPosition;
use crate::player::direction_enums::Direction;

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
    tx: Sender<BroadcastPosition>,
) {
    guard(shared.clone(), player_id, player).await;
    match websocket {
        Ok(mut websocket) => loop {
            let mut rx = tx.subscribe();

            tokio::select! {
              message = websocket.next() => {
                    match &message {
                        Some(Ok(Message::Close(_))) => {
                            println!("connection closed");
                            break;
                        }
                        Some(Ok(Message::Text(message))) => {
                            let deserialized_message: Result<ClientMessage, serde_json::Error> = serde_json::from_str(message);

                            match deserialized_message{
                                Ok(input) => {
                                    match input.action {
                                        player::action_enums::Action::Move => match input.direction {

                                            Direction::North => {
                                                let mut player_guard: tokio::sync::MutexGuard<
                                                    '_,
                                                    HashMap<Uuid, PlayerData>,
                                                > = shared.lock().await;
                                                let player_data: Option<&mut PlayerData> =
                                                    player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as  option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y -= 1.0;

                                                    //broadcast the postiion
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved North! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }

                                                }
                                            }

                                            Direction::Northwest => {
                                                let mut player_guard: tokio::sync::MutexGuard<
                                                    '_,
                                                    HashMap<Uuid, PlayerData>,
                                                > = shared.lock().await;
                                                let player_data: Option<&mut PlayerData> =
                                                    player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as  option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y -= FRAC_1_SQRT_2;
                                                    player.position.x -= FRAC_1_SQRT_2;

                                                    //broadcast the postiion
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved Northwest! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }

                                                }
                                            }

                                            Direction::Northeast => {
                                                let mut player_guard: tokio::sync::MutexGuard<
                                                    '_,
                                                    HashMap<Uuid, PlayerData>,
                                                > = shared.lock().await;
                                                let player_data: Option<&mut PlayerData> =
                                                    player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as  option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y -= FRAC_1_SQRT_2;
                                                    player.position.x += FRAC_1_SQRT_2;

                                                    //broadcast the postiion
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved Northeast! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }

                                                }
                                            }


                                            Direction::West => {
                                                let mut player_guard = shared.lock().await;
                                                let player_data = player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as  option can be None
                                                if let Some(player) = player_data {
                                                    player.position.x -= 1.0;

                                                    //broadcast the position
                                                   let broadcast_position =  tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved West! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }
                                                }
                                            }

                                            Direction::South=> {
                                                let mut player_guard = shared.lock().await;
                                                let player_data = player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y += 1.0;

                                                    //broadcast the position
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved South! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }
                                                }
                                            }

                                            Direction::Southeast=> {
                                                let mut player_guard = shared.lock().await;
                                                let player_data = player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y += FRAC_1_SQRT_2;
                                                    player.position.x += FRAC_1_SQRT_2;

                                                    //broadcast the position
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved Southeast! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }
                                                }
                                            }


                                            Direction::Southwest=> {
                                                let mut player_guard = shared.lock().await;
                                                let player_data = player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as option can be None
                                                if let Some(player) = player_data {
                                                    //using godots convention where y is reversed
                                                    player.position.y += FRAC_1_SQRT_2;
                                                    player.position.x -= FRAC_1_SQRT_2;

                                                    //broadcast the position
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved Southwest! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }
                                                }
                                            }

                                            Direction::East => {
                                                let mut player_guard = shared.lock().await;
                                                let player_data: Option<&mut PlayerData> =
                                                    player_guard.get_mut(&player_id);

                                                //checking the value if its not None, as option can be None
                                                if let Some(player) = player_data {
                                                    player.position.x += 1.0;

                                                    //broadcast the position
                                                    let broadcast_position = tx.send(BroadcastPosition { player_id, position: player.position });
                                                    match broadcast_position{
                                                        Ok(_) =>{
                                                            println!(
                                                                "Player: {player_id} moved East! position {:?}",
                                                                player.position
                                                            )
                                                        }
                                                        Err(error) =>{
                                                            println!("broadcast Error: {error:?}")
                                                        }
                                                    }
                                                }
                                            }

                                        },
                                    }
                                }
                                Err(error) =>{
                                    println!(
                                        "Failed to Deserialized the message: {error:?}"
                                    )
                                }
                            }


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
              }
              broadcast = rx.recv() =>{

                match broadcast{
                    Ok(player_broadcast) =>{
                        // filter only the one that is not the same player_id to prevent echo
                        if player_broadcast.player_id != player_id{
                            let converted_player_broadcast = serde_json::to_string(&player_broadcast);

                            match converted_player_broadcast{
                                Ok(received_broadcast) =>{
                                    let broadcast_message = websocket.send(Message::Text(received_broadcast.into())).await;

                                    match broadcast_message{
                                        Ok(_) =>{
                                            println!(
                                                "broadcast: {player_broadcast:?} to player: {player_id}"
                                            )
                                        }
                                        Err(error)=>{
                                            println!(
                                                "broadcast Receiving error {error:?}"
                                            )
                                        }
                                    }
                                }

                                Err(error) =>{
                                    println!(
                                        "Failed to Deserialized the message: {error:?}"
                                    )
                                }
                            }


                        }
                    }
                    Err(error) =>{
                        println!(
                            "player failed to receive {error:?}"
                        )
                    }
                }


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
    let (tx, _) = broadcast::channel::<BroadcastPosition>(16);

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
            position: Position { x: 0.0, y: 0.0 },
        };

        tokio::spawn(read_socket(
            websocket,
            shared.clone(),
            player_id,
            player,
            tx.clone(),
        ));
    }
}
