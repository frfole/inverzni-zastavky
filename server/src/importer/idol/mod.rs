mod error;
mod importer;
pub mod types;

const DATA_URL: &str = "https://dopravnimapy.kraj-lbc.cz/opendata/zastavky_gml_wgs84.zip";

/// Importer for IDOL (Integrated Transportation in the Liberec Region) related data
pub struct IdolImporter {}

impl IdolImporter {
    pub fn new() -> Self {
        Self {}
    }
}
