use crate::global::Position;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct BroadcastPosition {
    pub player_id: Uuid,
    pub position: Position,
}
