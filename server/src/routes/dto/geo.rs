use serde::Serialize;

/// Represents a point on Earth surface
#[derive(Serialize, Debug)]
pub struct Point {
    /// First coordinate (latitude) of the point in ESPG:4326
    pub x: f64,
    /// Second coordinate (longitude) of the point in ESPG:4326
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}
