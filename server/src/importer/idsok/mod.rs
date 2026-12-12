use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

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

impl Importer<'_> for IdsokImporter {
    const IDENTIFIER: &'_ str = "idsok-v1";
    const NAME: &'_ str = "Zastávky hromadné dopravy v Olomouckém kraji";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F60609460%2F2f45d1af07f3b3b6b2ecb3cc7e28855b",
        ),
        SourceLink::new(
            "About the dataset",
            "https://www.dataok.cz/datasets/3e42001252dc42fdbf5f3c8240be779e/about",
        ),
    ];
}

impl StopsImporter for IdsokImporter {}
