use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://services.arcgis.com/S6UQzkU4EoJgYA53/arcgis/rest/services/Autobusov%C3%A9_zast%C3%A1vky_IREDO/FeatureServer/22/query?where=1%3D1&outFields=objectid,obec,cast_obce,lokalita&outSR=4326&f=json";

pub struct PakImporter {}

impl PakImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for PakImporter {
    const IDENTIFIER: &'_ str = "pak-v1";
    const NAME: &'_ str = "Zastávky Pardubický kraj";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "About dataset",
            "https://data.pardubickykraj.cz/datasets/e37ccacd002d4909a0931ff62223d3b8/about",
        ),
    ];
}

impl StopsImporter for PakImporter {}
