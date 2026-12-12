use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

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

impl Importer<'_> for IdolImporter {
    const IDENTIFIER: &'_ str = "idol-v1";
    const NAME: &'_ str = "Zastávky IDOL";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70891508%2F651d1ecf37ece9ac4d6abfaf6a3ce65a",
        ),
        SourceLink::new(
            "Local metadata catalogue",
            "https://geoportal.kraj-lbc.cz/micka/record/basic/584954b2-b240-4296-97f8-ae62c371c416",
        ),
        SourceLink::new(
            "Description of data",
            "https://geoportal.kraj-lbc.cz/micka/record/basic/589d89be-b044-4e49-a321-49f8c371c416",
        ),
    ];
}

impl StopsImporter for IdolImporter {}
