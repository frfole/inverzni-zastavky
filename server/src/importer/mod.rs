use crate::importer::cisjr::CisjrImporter;
use std::path::PathBuf;

pub mod cisjr;

pub struct Importers {
    cisjr: CisjrImporter,
}

impl Importers {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            cisjr: CisjrImporter::new(data_dir.join("cisjr")),
        }
    }

    pub fn cisjr(&self) -> &CisjrImporter {
        &self.cisjr
    }
}
