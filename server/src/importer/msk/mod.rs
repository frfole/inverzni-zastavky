use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;

const DATA_URL: &str = "https://datamsk-mskraj.hub.arcgis.com/api/download/v1/items/0c8d67cd095543adb3ba08d4dc62c0cb/geojson?layers=0";

pub struct MskImporter {}

impl MskImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for MskImporter {
    const IDENTIFIER: &'_ str = "msk-v1";
    const NAME: &'_ str = "Zastávky veřejné hromadné dopravy v Moravskoslezském kraji";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70890692%2F13a9d4115f56cd383bac48e36dbcc2a1",
        ),
        SourceLink::new(
            "About dataset",
            "https://datamsk-mskraj.hub.arcgis.com/datasets/0c8d67cd095543adb3ba08d4dc62c0cb_0/about",
        ),
    ];
}

impl StopsImporter for MskImporter {}
