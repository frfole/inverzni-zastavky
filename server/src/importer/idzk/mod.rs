use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;

const DATA_URL: &str = "https://datahub.idzk.cz/geodata/zastavky_dle_druhu.geojson";

pub struct IdzkImporter {}

impl IdzkImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for IdzkImporter {
    const IDENTIFIER: &'_ str = "idzk-v1";
    const NAME: &'_ str = "Zastávky IDZK";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "Docs",
            "https://datahub.idzk.cz/dokumentace/geodata.html#zastavky-dle-druhu-dopravy",
        ),
    ];
}

impl StopsImporter for IdzkImporter {}
