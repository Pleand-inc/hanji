use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use hanji_engine::terminal::Size;
use serde::Deserialize;

use crate::failure::Failure;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
pub enum Program {
    #[serde(rename = "Claude Code")]
    ClaudeCode,
    #[serde(rename = "Codex CLI")]
    CodexCli,
    #[serde(rename = "zsh")]
    Zsh,
    #[serde(rename = "vim")]
    Vim,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    Main,
    Alternate,
}

#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Told {
    pub program: Program,
    pub version: String,
    pub screen: Screen,
    pub columns: u16,
    pub rows: u16,
    pub day: String,
}

impl Told {
    #[must_use]
    pub fn size(&self) -> Size {
        Size {
            columns: self.columns,
            rows: self.rows,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Recording {
    pub name: String,
    pub told: Told,
    pub output: Vec<u8>,
}

#[must_use]
pub fn folder_of_the_recordings() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("recordings")
}

pub fn recordings_in(folder: &Path) -> Result<Vec<Recording>, Failure> {
    files_in(folder)?
        .iter()
        .filter(|file| file.extension() == Some(OsStr::new("json")))
        .map(|file| recording_told_by(file))
        .collect()
}

pub fn files_in(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    let mut files = fs::read_dir(folder)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.path()))
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|cause| Failure::FileNotRead {
            file: folder.display().to_string(),
            cause,
        })?;
    files.sort();
    Ok(files)
}

pub fn bytes_of(file: &Path) -> Result<Vec<u8>, Failure> {
    fs::read(file).map_err(|cause| Failure::FileNotRead {
        file: file.display().to_string(),
        cause,
    })
}

fn recording_told_by(file: &Path) -> Result<Recording, Failure> {
    let told = serde_json::from_slice(&bytes_of(file)?).map_err(|cause| {
        Failure::RecordingNotUnderstood {
            file: file.display().to_string(),
            cause,
        }
    })?;
    Ok(Recording {
        name: file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        told,
        output: bytes_of(&file.with_extension("output"))?,
    })
}
