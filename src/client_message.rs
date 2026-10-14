use serde::Deserialize;

use crate::player;

#[derive(Debug, Deserialize)]
pub struct ClientMessage {
    pub action: player::action_enums::Action,
    // pub direction: player::direction_enums::Direction,
    pub direction: char,
}
