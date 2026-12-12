use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;

const DATA_URL: &str = "https://www.datakhk.cz/api/download/v1/items/ab928607832141f8bebb36261593107a/geojson?layers=0";

pub struct VdkhkImporter {}

impl VdkhkImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for VdkhkImporter {
    const IDENTIFIER: &'_ str = "vdkhk-v1";
    const NAME: &'_ str = "Zastávky VDKHK";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F70889546%2Ffd433e2ded5c585e2402bc57546ed990",
        ),
        SourceLink::new(
            "About the dataset",
            "https://www.datakhk.cz/datasets/ab928607832141f8bebb36261593107a_0/about",
        ),
    ];
}

impl StopsImporter for VdkhkImporter {}
