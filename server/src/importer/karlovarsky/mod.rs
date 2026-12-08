mod error;
mod importer;

const DATA_URL: &str = "https://www.datazapad.cz/api/download/v1/items/979283f4b7ec4b778b8eed7aab6917c3/geojson?layers=0";

pub struct KarlovarskyImporter {}

impl KarlovarskyImporter {
    pub fn new() -> Self {
        Self {}
    }
}
