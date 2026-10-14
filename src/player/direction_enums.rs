use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub enum Direction {
    North,
    NorthWest,
    West,
    SouthWest,
    South,
    SouthEast,
    East,
    NorthEast,
}
