use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StopsItemList {
    pub item_list: Vec<StopsSchema>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StopsSchema {
    /// ID of the node (group of bus stops)
    pub node: i32,
    /// ID of the post
    pub post: i32,
    /// Name of the stop
    pub name: String,
    /// Latitude of the stop
    pub latitude: Option<f64>,
    /// Longitude of the stop
    pub longitude: Option<f64>,
}
