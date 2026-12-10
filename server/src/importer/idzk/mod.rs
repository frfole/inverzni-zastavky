mod error;
mod importer;

const DATA_URL: &str = "https://datahub.idzk.cz/geodata/zastavky_dle_druhu.geojson";

pub struct IdzkImporter {}

impl IdzkImporter {
    pub fn new() -> Self {
        Self {}
    }
}
