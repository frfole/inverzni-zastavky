use serde::Deserialize;

#[derive(Deserialize)]
pub struct PakStops {
    pub features: Vec<PakStop>,
}

#[derive(Deserialize)]
pub struct PakStop {
    pub attributes: PakStopAttributes,
    pub geometry: PakStopGeometry,
}

#[derive(Deserialize)]
pub struct PakStopAttributesRaw {
    #[serde(rename = "OBJECTID")]
    pub object_id: i32,
    #[serde(rename = "obec")]
    pub municipality: Option<String>,
    #[serde(rename = "part")]
    pub part: Option<String>,
    #[serde(rename = "lokalita")]
    pub location: Option<String>,
}

#[derive(Deserialize)]
#[serde(from = "PakStopAttributesRaw")]
pub struct PakStopAttributes {
    pub object_id: i32,
    pub name: String,
}

#[derive(Deserialize)]
pub struct PakStopGeometry {
    #[serde(rename = "x")]
    pub x: f64,
    #[serde(rename = "y")]
    pub y: f64,
}

impl From<PakStopAttributesRaw> for PakStopAttributes {
    fn from(value: PakStopAttributesRaw) -> Self {
        Self {
            object_id: value.object_id,
            name: format!(
                "{},{},{}",
                value.municipality.as_deref().unwrap_or(""),
                value.municipality.as_deref().unwrap_or(""),
                value.municipality.as_deref().unwrap_or("")
            ),
        }
    }
}
