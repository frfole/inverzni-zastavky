use crate::routes::dto::geo::Point;
use serde::Serialize;

/// Represents an external stop
#[derive(Serialize, Debug)]
pub struct ExternalStop {
    /// ID of the stop
    pub id: i64,
    /// ID of the source of the stop
    pub source: i32,
    /// Name of the stop
    pub name: Option<String>,
    /// Location of the stop
    pub location: Point,
    /// True if the stop is part of bigger cluster, false otherwise
    pub is_group_member: bool,
}

impl ExternalStop {
    pub fn new(
        id: i64,
        source: i32,
        name: Option<String>,
        location: Point,
        is_group_member: bool,
    ) -> Self {
        Self {
            id,
            source,
            name,
            location,
            is_group_member,
        }
    }
}
