use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;
mod types;

// TODO: find why the reqwest with TLS fails
const DATA_URL: &str = "http://mapy.plzensky-kraj.cz/ArcGIS/rest/services/zastavky/MapServer/1/query?where=1%3D1&returnCountOnly=false&returnIdsOnly=false&returnGeometry=true&outSR=4326&outFields=OBJECTID%2COZNACENI&f=pjson";

pub struct IdpkImporter {}

impl IdpkImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for IdpkImporter {
    const IDENTIFIER: &'_ str = "idpk-v1";
    const NAME: &'_ str = "Zastávky IDP";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Donwload link", DATA_URL),
        SourceLink::new("Map view", "https://mapy.plzensky-kraj.cz/gis/zastavky/"),
        SourceLink::new(
            "Map service",
            "https://mapy.plzensky-kraj.cz/ArcGIS/rest/services/zastavky/MapServer",
        ),
    ];
}

impl StopsImporter for IdpkImporter {}
