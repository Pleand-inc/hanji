use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use hanji_configuration::lines::files::FILE_OF_THE_LINES;
use hanji_configuration::loading::{FILE_OF_THE_SETTINGS, FIRST_FILE};
use hanji_configuration::quiet::Quiet;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher, recommended_watcher};

use crate::configuration::folder::Folder;

const MOST_LINKS_IN_A_ROW: usize = 32;

#[derive(Debug)]
pub enum NotWatched {
    NoWake(io::Error),
    NoWatcher(notify::Error),
    Folder {
        folder: PathBuf,
        cause: notify::Error,
    },
}

impl fmt::Display for NotWatched {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWake(cause) => write!(
                formatter,
                "the watcher of the configuration cannot wake the app: {cause}"
            ),
            Self::NoWatcher(cause) => write!(
                formatter,
                "the files of the configuration cannot be watched: {cause}"
            ),
            Self::Folder { folder, cause } => {
                write!(formatter, "{} cannot be watched: {cause}", folder.display())
            }
        }
    }
}

#[derive(Debug)]
enum Change {
    At(Vec<PathBuf>),
    Anywhere,
}

impl Change {
    fn of(event: notify::Result<Event>) -> Option<Self> {
        match event {
            Ok(event) if event.need_rescan() => Some(Self::Anywhere),
            Ok(Event {
                kind: EventKind::Access(_),
                ..
            }) => None,
            Ok(event) => Some(Self::At(event.paths)),
            Err(_) => Some(Self::Anywhere),
        }
    }
}

#[derive(Debug)]
pub struct Watching {
    pub quiet: Quiet,
    watcher: RecommendedWatcher,
    changes: Receiver<Change>,
    wakes: UnixStream,
    paths: BTreeSet<PathBuf>,
    folders: BTreeSet<PathBuf>,
}

fn with_its_folders_resolved(path: &Path) -> PathBuf {
    let Some((folder, name)) = path.parent().zip(path.file_name()) else {
        return path.to_path_buf();
    };
    folder.canonicalize().map_or_else(
        |_| with_its_folders_resolved(folder).join(name),
        |folder| folder.join(name),
    )
}

fn steps_to(path: &Path) -> Vec<PathBuf> {
    let mut steps = vec![with_its_folders_resolved(path)];
    for _ in 0..MOST_LINKS_IN_A_ROW {
        let Some(step) = steps.last() else {
            break;
        };
        let Ok(target) = fs::read_link(step) else {
            break;
        };
        let target = step
            .parent()
            .map(|folder| folder.join(&target))
            .unwrap_or(target);
        steps.push(with_its_folders_resolved(&target));
    }
    steps
}

fn nearest_folder_of(path: &Path) -> Option<PathBuf> {
    path.ancestors()
        .skip(1)
        .find(|folder| folder.is_dir())
        .map(Path::to_path_buf)
}

fn changed_after(path: &Path, time: SystemTime) -> bool {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let limit = (
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        i64::from(since.subsec_nanos()),
    );
    fs::symlink_metadata(path)
        .is_ok_and(|metadata| (metadata.ctime(), metadata.ctime_nsec()) > limit)
}

impl Watching {
    pub fn start() -> Result<Self, NotWatched> {
        let (sender, changes) = channel();
        let (wakes, mut waking) = UnixStream::pair().map_err(NotWatched::NoWake)?;
        for end in [&wakes, &waking] {
            end.set_nonblocking(true).map_err(NotWatched::NoWake)?;
        }
        let watcher = recommended_watcher(move |event| {
            if let Some(change) = Change::of(event)
                && sender.send(change).is_ok()
            {
                waking.write_all(&[0]).unwrap_or_else(drop);
            }
        })
        .map_err(NotWatched::NoWatcher)?;
        Ok(Self {
            quiet: Quiet::default(),
            watcher,
            changes,
            wakes,
            paths: BTreeSet::new(),
            folders: BTreeSet::new(),
        })
    }

    pub fn follow(
        &mut self,
        (folder, asked): (&Folder, &[String]),
        (read_at, now): (SystemTime, Instant),
    ) -> Vec<NotWatched> {
        let always = [FIRST_FILE, FILE_OF_THE_SETTINGS, FILE_OF_THE_LINES];
        let files = asked
            .iter()
            .map(String::as_str)
            .chain(always)
            .map(|file| folder.path_of(file));
        self.paths = files
            .chain([folder.root.clone()])
            .flat_map(|path| steps_to(&path))
            .collect();
        let folders: BTreeSet<PathBuf> = self
            .paths
            .iter()
            .filter_map(|path| nearest_folder_of(path))
            .collect();
        for left in self.folders.difference(&folders) {
            self.watcher.unwatch(left).unwrap_or_else(drop);
        }
        let mut failures = Vec::new();
        let mut watched: BTreeSet<PathBuf> = self.folders.intersection(&folders).cloned().collect();
        for folder in folders.difference(&self.folders) {
            match self.watcher.watch(folder, RecursiveMode::NonRecursive) {
                Ok(()) => {
                    watched.insert(folder.clone());
                }
                Err(cause) => failures.push(NotWatched::Folder {
                    folder: folder.clone(),
                    cause,
                }),
            }
        }
        let is_one_new = watched.difference(&self.folders).next().is_some();
        self.folders = watched;
        if is_one_new && self.paths.iter().any(|path| changed_after(path, read_at)) {
            self.quiet.note_a_change(now);
        }
        failures
    }

    fn concerns(&self, change: &Change) -> bool {
        match change {
            Change::Anywhere => true,
            Change::At(paths) => paths.iter().any(|changed| {
                if self.folders.contains(changed) && !self.paths.contains(changed) {
                    return !changed.exists();
                }
                self.paths.iter().any(|path| path.starts_with(changed))
            }),
        }
    }

    pub fn take_the_changes(&mut self, now: Instant) -> io::Result<()> {
        let mut bytes = [0; 64];
        loop {
            match self.wakes.read(&mut bytes) {
                Ok(0) => break,
                Ok(_) => {}
                Err(cause) if cause.kind() == ErrorKind::WouldBlock => break,
                Err(cause) if cause.kind() == ErrorKind::Interrupted => {}
                Err(cause) => return Err(cause),
            }
        }
        let changes: Vec<Change> = self.changes.try_iter().collect();
        if changes.iter().any(|change| self.concerns(change)) {
            self.quiet.note_a_change(now);
        }
        Ok(())
    }
}

impl AsFd for Watching {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.wakes.as_fd()
    }
}
