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
