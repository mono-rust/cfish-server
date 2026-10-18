use crate::global::Position;
pub mod action_enums;
pub mod broadcast_position;
pub mod direction_enums;

#[derive(Debug)]
pub struct PlayerData {
    pub player_id: String,
    pub player_name: String,
    pub position: Position,
}
