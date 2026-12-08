mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://tabule.portabo.cz/api/v1-tabule/cis/GetStations/";

pub struct DukImporter {}

impl DukImporter {
    pub fn new() -> Self {
        Self {}
    }
}
