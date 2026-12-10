use serde::Deserialize;

#[derive(Deserialize)]
pub struct IdpkStops {
    pub features: Vec<IdpkStop>,
}

#[derive(Deserialize)]
pub struct IdpkStop {
    pub attributes: IdpkStopAttributes,
    pub geometry: IdpkStopGeometry,
}

#[derive(Deserialize)]
pub struct IdpkStopAttributes {
    #[serde(rename = "OBJECTID")]
    pub object_id: i32,
    #[serde(rename = "OZNACENI")]
    pub name: String,
}

#[derive(Deserialize)]
pub struct IdpkStopGeometry {
    #[serde(rename = "x")]
    pub x: f64,
    #[serde(rename = "y")]
    pub y: f64,
}
