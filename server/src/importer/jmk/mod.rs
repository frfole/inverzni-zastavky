mod error;
mod importer;

const DATA_URL: &str =
    "https://data.brno.cz/api/download/v1/items/747a824783044377b6d07a8060e7769d/geojson?layers=0";

pub struct JmkImporter {}

impl JmkImporter {
    pub fn new() -> Self {
        Self {}
    }
}
