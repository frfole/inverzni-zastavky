use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;

const DATA_URL: &str =
    "https://data.brno.cz/api/download/v1/items/747a824783044377b6d07a8060e7769d/geojson?layers=0";

pub struct JmkImporter {}

impl JmkImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for JmkImporter {
    const IDENTIFIER: &'_ str = "idsjmk-v1";
    const NAME: &'_ str = "Zastávky veřejné dopravy v Jihomoravském kraji";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F44992785%2F53fee3b4f23a01638dd89dbbdfdee037",
        ),
        SourceLink::new(
            "About the dataset",
            "https://data.brno.cz/datasets/747a824783044377b6d07a8060e7769d/about",
        ),
        SourceLink::new(
            "Docs",
            "https://docs.google.com/document/d/18DNCqXtyOlhY1k8WqUysC75RAQaISTVkPvuMjRr4v-o",
        ),
    ];
}

impl StopsImporter for JmkImporter {}
