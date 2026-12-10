mod error;
mod importer;

const DATA_URL: &str = "https://datamsk-mskraj.hub.arcgis.com/api/download/v1/items/0c8d67cd095543adb3ba08d4dc62c0cb/geojson?layers=0";

pub struct MskImporter {}

impl MskImporter {
    pub fn new() -> Self {
        Self {}
    }
}
