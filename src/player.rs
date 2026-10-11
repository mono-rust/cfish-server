use crate::global::Position;

#[derive(Debug)]
pub struct PlayerData {
    pub player_id: String,
    pub player_name: String,
    pub position: Position,
}
