mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://services.arcgis.com/S6UQzkU4EoJgYA53/arcgis/rest/services/Autobusov%C3%A9_zast%C3%A1vky_IREDO/FeatureServer/22/query?where=1%3D1&outFields=objectid,obec,cast_obce,lokalita&outSR=4326&f=json";

pub struct PakImporter {}

impl PakImporter {
    pub fn new() -> Self {
        Self {}
    }
}
