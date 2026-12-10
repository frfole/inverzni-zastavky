mod error;
mod importer;

const DATA_URL: &str =
    "https://www.dataok.cz/api/download/v1/items/3e42001252dc42fdbf5f3c8240be779e/geojson?layers=0";

pub struct IdsokImporter {}

impl IdsokImporter {
    pub fn new() -> Self {
        Self {}
    }
}
