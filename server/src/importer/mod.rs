use crate::importer::cisjr::CisjrImporter;
use crate::importer::idol::IdolImporter;
use std::path::PathBuf;

pub mod cisjr;
pub mod idol;

pub struct Importers {
    cisjr: CisjrImporter,
    idol: IdolImporter,
}

impl Importers {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            cisjr: CisjrImporter::new(data_dir.join("cisjr")),
            idol: IdolImporter::new(),
        }
    }

    pub fn cisjr(&self) -> &CisjrImporter {
        &self.cisjr
    }

    pub fn idol(&self) -> &IdolImporter {
        &self.idol
    }
}
