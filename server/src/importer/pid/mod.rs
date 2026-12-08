mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://data.pid.cz/stops/json/stops.json";

pub struct PidImporter {}

impl PidImporter {
    pub fn new() -> Self {
        Self {}
    }
}
