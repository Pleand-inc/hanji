#[cfg(unix)]
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Instant;

use hanji_protocol::versions::Versions;
use hanji_system::User;

use super::limits::Limits;
use crate::programs::Variables;

#[derive(Debug)]
pub struct Settings {
    pub user: User,
    pub home: PathBuf,
    pub folder: PathBuf,
    pub log: PathBuf,
    #[cfg(unix)]
    pub helper: PathBuf,
    pub environment: Variables,
    #[cfg(unix)]
    pub caffeinate: PathBuf,
    pub ps: Option<PathBuf>,
    pub spoken: Versions,
    pub limits: Limits,
    pub clock: fn() -> Instant,
    pub ends_with_its_input: bool,
    #[cfg(unix)]
    pub words: Vec<OsString>,
}
