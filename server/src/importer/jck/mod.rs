mod error;
mod importer;

const DATA_URL: &str =
    "https://geoportal.kraj-jihocesky.gov.cz/portal/media/Soubory/opendata/zastavky_JCK_SHP.zip";

pub struct JckImporter {}

impl JckImporter {
    pub fn new() -> Self {
        Self {}
    }
}
