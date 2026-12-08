mod error;
mod importer;

const DATA_URL: &str = "https://www.datakhk.cz/api/download/v1/items/ab928607832141f8bebb36261593107a/geojson?layers=0";

pub struct VdkhkImporter {}

impl VdkhkImporter {
    pub fn new() -> Self {
        Self {}
    }
}
