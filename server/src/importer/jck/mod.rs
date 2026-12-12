use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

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

impl Importer<'_> for JckImporter {
    const IDENTIFIER: &'_ str = "jck-v1";
    const NAME: &'_ str = "Zastávky JcK";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70890650%2F227359046",
        ),
        SourceLink::new(
            "Dataset docs",
            "https://geoportal.kraj-jihocesky.gov.cz/portal/mapy/doprava-a-silnicni-hospodarstvi/zastavky-verejne-dopravy",
        ),
    ];
}

impl StopsImporter for JckImporter {}
