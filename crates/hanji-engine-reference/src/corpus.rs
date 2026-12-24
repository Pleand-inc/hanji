use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::known::is_named_by_the_spec;
use crate::recordings::{bytes_of, files_in};
use crate::steps::Divider;

const START_OF_A_NAME_IN_THE_CORPUS_OF_THE_REFERENCE: &str = "id_";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Input {
    pub file: String,
    pub bytes: Vec<u8>,
}

impl Input {
    #[must_use]
    pub fn holds_only_what_the_spec_names(&self) -> bool {
        Divider::default()
            .steps_in(&self.bytes)
            .iter()
            .all(is_named_by_the_spec)
    }
}

#[must_use]
pub fn folder_of_the_corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../hanji-engine/fuzz/seeds/stream")
}

fn is_of_the_reference(file: &Path) -> bool {
    file.file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| name.starts_with(START_OF_A_NAME_IN_THE_CORPUS_OF_THE_REFERENCE))
}

pub fn corpus_of_the_reference() -> Result<Vec<Input>, Failure> {
    files_in(&folder_of_the_corpus())?
        .iter()
        .filter(|file| is_of_the_reference(file))
        .map(|file| {
            Ok(Input {
                file: file.display().to_string(),
                bytes: bytes_of(file)?.into_iter().skip(1).collect(),
            })
        })
        .collect()
}
