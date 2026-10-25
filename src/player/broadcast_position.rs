use crate::global::Position;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct BroadcastPosition {
    pub player_id: Uuid,
    pub position: Position,
}
