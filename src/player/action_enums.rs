use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub enum Action {
    Move,
}
