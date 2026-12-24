use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Access, access};

const PROGRAM: &str = "hanji-holder";
const OF_THE_NEXT_VERSION: &str = "next";
const OF_THE_LAST_VERSION: &str = "last";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SeenProgram {
    device: u64,
    inode: u64,
    bytes: u64,
    changed: (i64, i64),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceBefore {
    HeldTheLastVersion,
    WasEmpty,
}

#[derive(Debug)]
pub struct Places {
    present: PathBuf,
    next: PathBuf,
    last: PathBuf,
}

fn removed(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

impl Places {
    pub fn in_folder(folder: &Path) -> Self {
        let present = folder.join(PROGRAM);
        Self {
            next: present.with_added_extension(OF_THE_NEXT_VERSION),
            last: present.with_added_extension(OF_THE_LAST_VERSION),
            present,
        }
    }

    pub fn present(&self) -> &Path {
        &self.present
    }

    pub fn next(&self) -> &Path {
        &self.next
    }

    pub fn next_that_lies_ready(&self) -> io::Result<SeenProgram> {
        access(&self.next, Access::EXEC_OK)?;
        let facts = fs::metadata(&self.next)?;
        if !facts.is_file() {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(SeenProgram {
            device: facts.dev(),
            inode: facts.ino(),
            bytes: facts.len(),
            changed: (facts.mtime(), facts.mtime_nsec()),
        })
    }

    pub fn put_the_next_in_place(&self, tried: SeenProgram) -> io::Result<PlaceBefore> {
        if self.next_that_lies_ready()? != tried {
            return Err(ErrorKind::NotFound.into());
        }
        removed(&self.last)?;
        let before = match fs::hard_link(&self.present, &self.last) {
            Ok(()) => PlaceBefore::HeldTheLastVersion,
            Err(cause) if cause.kind() == ErrorKind::NotFound => PlaceBefore::WasEmpty,
            Err(cause) => return Err(cause),
        };
        fs::rename(&self.next, &self.present)?;
        Ok(before)
    }

    pub fn give_the_place_back(&self, before: PlaceBefore) -> io::Result<()> {
        match before {
            PlaceBefore::HeldTheLastVersion => fs::rename(&self.last, &self.present),
            PlaceBefore::WasEmpty => removed(&self.present),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process;

    use super::{PlaceBefore, Places};

    struct Folder {
        path: PathBuf,
        places: Places,
    }

    impl Folder {
        fn named(name: &str) -> Self {
            let path = env::temp_dir().join(format!("hp-{}-{name}", process::id()));
            fs::create_dir_all(&path).unwrap();
            let places = Places::in_folder(&path);
            Self { path, places }
        }

        fn holds(&self, name: &str, text: &str) {
            let path = self.path.join(name);
            fs::write(&path, text).unwrap();
            fs::set_permissions(path, Permissions::from_mode(0o700)).unwrap();
        }

        fn text(&self, name: &str) -> Option<String> {
            fs::read_to_string(self.path.join(name)).ok()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.path).unwrap_or_default();
        }
    }

    #[test]
    fn the_place_goes_to_the_next_version_and_back() {
        let folder = Folder::named("back");
        for (name, text) in [
            ("hanji-holder", "old"),
            ("hanji-holder.next", "new"),
            ("hanji-holder.last", "older"),
        ] {
            folder.holds(name, text);
        }
        let tried = folder.places.next_that_lies_ready().unwrap();
        let before = folder.places.put_the_next_in_place(tried).unwrap();
        assert_eq!(before, PlaceBefore::HeldTheLastVersion);
        assert_eq!(folder.text("hanji-holder").as_deref(), Some("new"));
        assert_eq!(folder.text("hanji-holder.last").as_deref(), Some("old"));
        assert_eq!(folder.text("hanji-holder.next"), None);
        folder.places.give_the_place_back(before).unwrap();
        assert_eq!(folder.text("hanji-holder").as_deref(), Some("old"));
        assert_eq!(folder.text("hanji-holder.last"), None);
    }

    #[test]
    fn a_version_that_was_not_tried_gets_no_place() {
        let folder = Folder::named("untried");
        folder.holds("hanji-holder", "old");
        folder.holds("hanji-holder.next", "new");
        let tried = folder.places.next_that_lies_ready().unwrap();
        folder.holds("hanji-holder.next", "another one");
        assert!(folder.places.put_the_next_in_place(tried).is_err());
        assert_eq!(folder.text("hanji-holder").as_deref(), Some("old"));
    }

    #[test]
    fn a_file_that_cannot_be_run_is_no_next_version() {
        let folder = Folder::named("not-run");
        assert!(folder.places.next_that_lies_ready().is_err());
        folder.holds("hanji-holder.next", "new");
        let next = folder.path.join("hanji-holder.next");
        fs::set_permissions(next, Permissions::from_mode(0o600)).unwrap();
        assert!(folder.places.next_that_lies_ready().is_err());
    }
}
