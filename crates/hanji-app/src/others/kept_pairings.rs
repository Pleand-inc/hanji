use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use hanji_channel::{Attempts, CodeOutcome};
use hanji_trust::DeviceId;
use serde::{Deserialize, Serialize};

const NAME_OF_THE_FILE: &str = "pairings";
const MILLISECONDS_IN_A_SECOND: u64 = 1_000;

#[derive(Default, Serialize, Deserialize)]
struct Written {
    codes_failed_at: Vec<u64>,
    unproven_code_ends_at: Option<u64>,
    approved_and_not_joined: Vec<[u8; 32]>,
}

#[derive(Debug)]
pub struct KeptPairings {
    path: PathBuf,
    codes_failed_at: Vec<u64>,
    unproven_code_ends_at: Option<u64>,
    approved_and_not_joined: BTreeSet<DeviceId>,
}

fn written_in(path: &Path) -> io::Result<Written> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::from),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(Written::default()),
        Err(cause) => Err(cause),
    }
}

impl KeptPairings {
    #[must_use]
    pub fn in_the_folder(folder: &Path, now: u64) -> Self {
        let path = folder.join(NAME_OF_THE_FILE);
        let written = written_in(&path).unwrap_or_else(|cause| {
            eprintln!("hanji-app: what was kept of the pairings was not read: {cause}");
            Written::default()
        });
        let mut kept = Self {
            path,
            unproven_code_ends_at: written.unproven_code_ends_at,
            codes_failed_at: written
                .codes_failed_at
                .into_iter()
                .filter(|failed_at| *failed_at <= now)
                .collect(),
            approved_and_not_joined: written
                .approved_and_not_joined
                .into_iter()
                .map(DeviceId::from_bytes)
                .collect(),
        };
        if let Some(ends_at) = kept.unproven_code_ends_at {
            kept.note_the_end_of_a_code(CodeOutcome::Failed, ends_at.min(now));
        }
        kept
    }

    fn keep(&self) {
        let written = Written {
            codes_failed_at: self.codes_failed_at.clone(),
            unproven_code_ends_at: self.unproven_code_ends_at,
            approved_and_not_joined: self
                .approved_and_not_joined
                .iter()
                .map(|device| *device.bytes())
                .collect(),
        };
        let new = self.path.with_added_extension("new");
        let kept = serde_json::to_vec(&written)
            .map_err(io::Error::from)
            .and_then(|bytes| fs::write(&new, bytes))
            .and_then(|()| fs::rename(&new, &self.path));
        if let Err(cause) = kept {
            eprintln!("hanji-app: the pairings were not kept: {cause}");
        }
    }

    #[must_use]
    pub fn next_code_at(&self, now: u64) -> Option<u64> {
        let mut attempts = Attempts::none();
        for failed_at in &self.codes_failed_at {
            attempts.note(
                CodeOutcome::Failed,
                failed_at.saturating_mul(MILLISECONDS_IN_A_SECOND),
            );
        }
        attempts
            .next_code_at(now.saturating_mul(MILLISECONDS_IN_A_SECOND))
            .map(|at| at / MILLISECONDS_IN_A_SECOND)
    }

    fn has_a_full_row(&self) -> bool {
        self.codes_failed_at
            .last()
            .is_some_and(|last| self.next_code_at(*last).is_some())
    }

    pub fn note_the_end_of_a_code(&mut self, outcome: CodeOutcome, now: u64) {
        match outcome {
            CodeOutcome::NobodyEntered => return,
            CodeOutcome::Matched => self.codes_failed_at.clear(),
            CodeOutcome::Failed => {
                if self.has_a_full_row() {
                    self.codes_failed_at.clear();
                }
                self.codes_failed_at.push(now);
            }
        }
        self.unproven_code_ends_at = None;
        self.keep();
    }

    pub fn note_how_a_code_stands(&mut self, outcome: CodeOutcome, ends_at: u64) {
        match outcome {
            CodeOutcome::NobodyEntered => {}
            CodeOutcome::Failed => {
                if self.unproven_code_ends_at.is_none() {
                    self.unproven_code_ends_at = Some(ends_at);
                    self.keep();
                }
            }
            CodeOutcome::Matched => {
                if self.unproven_code_ends_at.take().is_some() {
                    self.codes_failed_at.clear();
                    self.keep();
                }
            }
        }
    }

    #[must_use]
    pub fn waits_for_the_joining_of(&self, device: DeviceId) -> bool {
        self.approved_and_not_joined.contains(&device)
    }

    pub fn note_the_approval_of(&mut self, device: DeviceId) {
        if self.approved_and_not_joined.insert(device) {
            self.keep();
        }
    }

    pub fn note_that_it_joined_or_left(&mut self, device: DeviceId) {
        if self.approved_and_not_joined.remove(&device) {
            self.keep();
        }
    }
}
