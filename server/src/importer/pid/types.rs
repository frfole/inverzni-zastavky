use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PidStops {
    pub stop_groups: Vec<StopGroup>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StopGroup {
    pub name: String,
    pub avg_lat: f64,
    pub avg_lon: f64,
}
