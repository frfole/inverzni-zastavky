use crate::importer::cisjr::CisjrImporter;
use crate::importer::duk::DukImporter;
use crate::importer::idol::IdolImporter;
use crate::importer::idpk::IdpkImporter;
use crate::importer::idsok::IdsokImporter;
use crate::importer::idzk::IdzkImporter;
use crate::importer::jck::JckImporter;
use crate::importer::jmk::JmkImporter;
use crate::importer::karlovarsky::KarlovarskyImporter;
use crate::importer::msk::MskImporter;
use crate::importer::pak::PakImporter;
use crate::importer::pid::PidImporter;
use crate::importer::vdkhk::VdkhkImporter;
use std::path::PathBuf;

pub mod cisjr;
pub mod common;
pub mod duk;
pub mod idol;
pub mod idpk;
pub mod idsok;
pub mod idzk;
pub mod jck;
pub mod jmk;
pub mod karlovarsky;
pub mod msk;
pub mod pak;
pub mod pid;
pub mod vdkhk;

pub struct Importers {
    cisjr: CisjrImporter,
    idol: IdolImporter,
    karlovarsky: KarlovarskyImporter,
    vdkhk: VdkhkImporter,
    duk: DukImporter,
    pid: PidImporter,
    jck: JckImporter,
    msk: MskImporter,
    idpk: IdpkImporter,
    pak: PakImporter,
    idsok: IdsokImporter,
    jmk: JmkImporter,
    idzk: IdzkImporter,
}

impl Importers {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            cisjr: CisjrImporter::new(data_dir.join("cisjr")),
            idol: IdolImporter::new(),
            karlovarsky: KarlovarskyImporter::new(),
            vdkhk: VdkhkImporter::new(),
            duk: DukImporter::new(),
            pid: PidImporter::new(),
            jck: JckImporter::new(),
            msk: MskImporter::new(),
            idpk: IdpkImporter::new(),
            pak: PakImporter::new(),
            idsok: IdsokImporter::new(),
            jmk: JmkImporter::new(),
            idzk: IdzkImporter::new(),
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

    pub fn duk(&self) -> &DukImporter {
        &self.duk
    }

    pub fn pid(&self) -> &PidImporter {
        &self.pid
    }

    pub fn jck(&self) -> &JckImporter {
        &self.jck
    }

    pub fn msk(&self) -> &MskImporter {
        &self.msk
    }

    pub fn idpk(&self) -> &IdpkImporter {
        &self.idpk
    }

    pub fn pak(&self) -> &PakImporter {
        &self.pak
    }

    pub fn idsok(&self) -> &IdsokImporter {
        &self.idsok
    }

    pub fn jmk(&self) -> &JmkImporter {
        &self.jmk
    }

    pub fn idzk(&self) -> &IdzkImporter {
        &self.idzk
    }
}
