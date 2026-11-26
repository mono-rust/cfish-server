use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub enum Direction {
    North,
    Northwest,
    West,
    Southwest,
    South,
    Southeast,
    East,
    Northeast,
}
