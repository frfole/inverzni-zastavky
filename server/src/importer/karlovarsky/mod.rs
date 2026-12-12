use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;

const DATA_URL: &str = "https://www.datazapad.cz/api/download/v1/items/979283f4b7ec4b778b8eed7aab6917c3/geojson?layers=0";

pub struct KarlovarskyImporter {}

impl KarlovarskyImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for KarlovarskyImporter {
    const IDENTIFIER: &'_ str = "kvk-v1";
    const NAME: &'_ str = "Zastávky Karlovarský kraj";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70891168%2Fd8a1809eda2ad961cd7cb9cbae0c87e4",
        ),
        SourceLink::new(
            "About the dataset",
            "https://www.datazapad.cz/datasets/979283f4b7ec4b778b8eed7aab6917c3/about",
        ),
    ];
}

impl StopsImporter for KarlovarskyImporter {}
