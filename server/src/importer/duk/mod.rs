use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://tabule.portabo.cz/api/v1-tabule/cis/GetStations";

pub struct DukImporter {}

impl DukImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for DukImporter {
    const IDENTIFIER: &'_ str = "duk-v1";
    const NAME: &'_ str = "Zastávky DUK";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70892156%2F1fdd8e72bedfc2cf53c322f799937ef3",
        ),
        SourceLink::new("API docs", "https://tabule.portabo.cz/api/v1-tabule"),
    ];
}

impl StopsImporter for DukImporter {}
