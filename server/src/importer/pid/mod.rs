use crate::importer::common::importer::{Importer, SourceLink, StopsImporter};

mod error;
mod importer;
mod types;

const DATA_URL: &str = "https://data.pid.cz/stops/json/stops.json";

pub struct PidImporter {}

impl PidImporter {
    pub fn new() -> Self {
        Self {}
    }
}

impl Importer<'_> for PidImporter {
    const IDENTIFIER: &'_ str = "pid-v1";
    const NAME: &'_ str = "Zastávky PID";
    const SOURCE_LINKS: &'_ [SourceLink<'_>] = &[
        SourceLink::new("Download link", DATA_URL),
        SourceLink::new(
            "NKD link",
            "https://data.gov.cz/datov%C3%A1-sada?iri=https%3A%2F%2Fdata.gov.cz%2Fzdroj%2Fdatov%C3%A9-sady%2F60437359%2Fb1cfab140bb42c068906fd5364113110",
        ),
        SourceLink::new("Description", "https://pid.cz/o-systemu/opendata/#h-stops"),
    ];
}

impl StopsImporter for PidImporter {}
