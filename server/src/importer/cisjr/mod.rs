mod database;
mod download;
mod error;
mod importer;
pub mod netex;

use std::path::PathBuf;

pub struct CisjrImporter {
    work_dir: PathBuf,
}

impl CisjrImporter {
    pub fn new(work_dir: PathBuf) -> Self {
        Self { work_dir }
    }
}
