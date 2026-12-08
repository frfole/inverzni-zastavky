use crate::importer::cisjr::CisjrImporter;
use crate::importer::idol::IdolImporter;
use crate::importer::karlovarsky::KarlovarskyImporter;
use crate::importer::vdkhk::VdkhkImporter;
use std::path::PathBuf;

pub mod cisjr;
pub mod idol;
pub mod karlovarsky;
mod utils;
pub mod vdkhk;

pub struct Importers {
    cisjr: CisjrImporter,
    idol: IdolImporter,
    karlovarsky: KarlovarskyImporter,
    vdkhk: VdkhkImporter,
}

impl Importers {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            cisjr: CisjrImporter::new(data_dir.join("cisjr")),
            idol: IdolImporter::new(),
            karlovarsky: KarlovarskyImporter::new(),
            vdkhk: VdkhkImporter::new(),
        }
    }

    pub fn cisjr(&self) -> &CisjrImporter {
        &self.cisjr
    }

    pub fn idol(&self) -> &IdolImporter {
        &self.idol
    }

    pub fn karlovarsky(&self) -> &KarlovarskyImporter {
        &self.karlovarsky
    }

    pub fn vdkhk(&self) -> &VdkhkImporter {
        &self.vdkhk
    }
}
