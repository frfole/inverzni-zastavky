mod download;
mod error;

use std::path::PathBuf;

pub struct CisjrImporter {
    work_dir: PathBuf,
}

impl CisjrImporter {
    pub fn new(work_dir: PathBuf) -> Self {
        Self { work_dir }
    }
}
