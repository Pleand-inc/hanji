#![cfg(test)]

use std::collections::BTreeSet;
use std::env::temp_dir;
use std::fmt::Write as _;
use std::fs::{self, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use hanji_app::update::failure::Failure;
use hanji_app::update::version::Version;
use hanji_app::update::{InstalledHanji, Wanted};
use sha2::{Digest, Sha256};

const GITHUB: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$@" >> "$here/asked"
while [ $# -gt 1 ]; do
  if [ "$1" = --output ]; then place=$2; fi
  shift
done
file="$here/served/${1#https://github.com/Pleand-inc/hanji/releases/}"
if [ -f "$file" ]; then
  cp "$file" "$place"
  printf 200
elif [ -f "$here/fails" ]; then
  echo "curl: the server failed" >&2
  cat "$here/fails"
  exit 22
else
  echo "curl: no such file" >&2
  printf 404
  exit 22
fi
"#;
pub const HANJI: &str = "org.example.hanji";

#[derive(Clone, Copy)]
pub struct App {
    pub version: &'static str,
    pub oldest_macos: &'static str,
    pub identifier: &'static str,
}

pub struct Said {
    pub lines: Vec<String>,
    pub done: Result<Option<PathBuf>, Failure>,
}

pub struct World {
    room: PathBuf,
    in_use: &'static str,
}

struct Heard<Hear: FnMut(&str)> {
    hear: Hear,
    line: Vec<u8>,
}

impl<Hear: FnMut(&str)> Write for Heard<Hear> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for byte in bytes {
            if *byte == b'\n' {
                (self.hear)(&String::from_utf8_lossy(&self.line));
                self.line.clear();
            } else {
                self.line.push(*byte);
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn run(program: &str, words: &[&str]) {
    let output = Command::new(program).args(words).output().unwrap();
    assert!(
        output.status.success(),
        "{program} {words:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

pub fn text_of(path: &Path) -> &str {
    path.to_str().unwrap()
}

pub fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

pub fn files_in(folder: &Path) -> BTreeSet<PathBuf> {
    let mut found = BTreeSet::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        let Ok(entries) = fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                folders.push(entry.path());
            } else {
                found.insert(entry.path().strip_prefix(folder).unwrap().to_owned());
            }
        }
    }
    found
}

pub fn checksum_line(name: &str, bytes: &[u8]) -> String {
    let mut line = String::new();
    for byte in Sha256::digest(bytes) {
        write!(line, "{byte:02x}").unwrap();
    }
    format!("{line}  {name}\n")
}

pub fn name_of_the_package(version: &str) -> String {
    format!("hanji-setup-{version}.pkg")
}

impl App {
    pub const fn of(version: &'static str) -> Self {
        Self {
            version,
            oldest_macos: "14.0",
            identifier: HANJI,
        }
    }

    pub fn put_at(self, place: &Path) {
        let programs = place.join("Contents/MacOS");
        fs::create_dir_all(&programs).unwrap();
        fs::copy("/usr/bin/true", programs.join("hanji-app")).unwrap();
        let resources = place.join("Contents/Resources");
        fs::create_dir_all(&resources).unwrap();
        fs::write(resources.join(format!("only-in-{}", self.version)), "").unwrap();
        fs::write(
            place.join("Contents/Info.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>hanji-app</string>
<key>CFBundleIdentifier</key><string>{}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>{}</string>
<key>LSMinimumSystemVersion</key><string>{}</string>
</dict></plist>
"#,
                self.identifier, self.version, self.oldest_macos
            ),
        )
        .unwrap();
        let requirement = format!("=designated => identifier \"{}\"", self.identifier);
        run(
            "/usr/bin/codesign",
            &[
                "--force",
                "--sign",
                "-",
                "--requirements",
                &requirement,
                text_of(place),
            ],
        );
    }
}

impl World {
    pub fn with(name: &str, installed: &'static str) -> Self {
        let room = temp_dir().join(format!("hanji-update-{name}-{}", process::id()));
        fs::create_dir_all(room.join("Applications")).unwrap();
        fs::create_dir_all(room.join("served")).unwrap();
        fs::write(room.join("curl"), GITHUB).unwrap();
        set_mode(&room.join("curl"), 0o755);
        let world = Self {
            room: fs::canonicalize(room).unwrap(),
            in_use: installed,
        };
        App::of(installed).put_at(&world.app());
        world
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.room.join(name)
    }

    pub fn app(&self) -> PathBuf {
        self.at("Applications/Hanji.app")
    }

    pub fn uses(&mut self, version: &'static str) {
        self.in_use = version;
    }

    pub fn installed(&self) -> InstalledHanji {
        InstalledHanji {
            in_use: Version::of(self.in_use).unwrap(),
            program: self.app().join("Contents/MacOS/hanji-app"),
            place: self.app(),
            folder: self.at("of-the-user"),
            curl: self.at("curl"),
        }
    }

    pub fn installed_version(&self) -> String {
        let files = files_in(&self.app());
        let mut versions = files.iter().filter_map(|file| {
            let name = file.file_name()?.to_str()?;
            name.strip_prefix("only-in-").map(str::to_owned)
        });
        let version = versions.next().unwrap();
        assert_eq!(versions.next(), None);
        run(
            "/usr/bin/codesign",
            &["--verify", "--strict", text_of(&self.app())],
        );
        version
    }

    pub fn package_of(&self, app: App) -> Vec<u8> {
        let scratch = self.at(&format!("scratch-{}", app.version));
        let root = scratch.join("root");
        app.put_at(&root.join("Hanji.app"));
        Self::package_from(&scratch)
    }

    pub fn package_from(scratch: &Path) -> Vec<u8> {
        let component = scratch.join("hanji.pkg");
        let package = scratch.join("whole.pkg");
        run(
            "/usr/bin/pkgbuild",
            &[
                "--root",
                text_of(&scratch.join("root")),
                "--identifier",
                HANJI,
                "--version",
                "1",
                "--install-location",
                "/Applications",
                text_of(&component),
            ],
        );
        run(
            "/usr/bin/productbuild",
            &["--package", text_of(&component), text_of(&package)],
        );
        let bytes = fs::read(&package).unwrap();
        fs::remove_dir_all(scratch).unwrap();
        bytes
    }

    pub fn put_the_files(folder: &Path, (version, package): (&str, &[u8])) {
        fs::create_dir_all(folder).unwrap();
        let name = name_of_the_package(version);
        fs::write(folder.join("SHA256SUMS"), checksum_line(&name, package)).unwrap();
        fs::write(folder.join(name), package).unwrap();
    }

    pub fn release(&self, version: &'static str) {
        let package = self.package_of(App::of(version));
        self.release_with(version, &package);
    }

    pub fn release_with(&self, version: &str, package: &[u8]) {
        let folder = self.at(&format!("served/download/v{version}"));
        Self::put_the_files(&folder, (version, package));
        let latest = self.at("served/latest/download");
        fs::create_dir_all(&latest).unwrap();
        fs::copy(folder.join("SHA256SUMS"), latest.join("SHA256SUMS")).unwrap();
    }

    pub fn asked(&self) -> Vec<String> {
        fs::read_to_string(self.at("asked"))
            .unwrap_or_default()
            .lines()
            .map(|line| line.split(' ').next_back().unwrap().to_owned())
            .collect()
    }

    pub fn assert_that_nothing_was_asked(&self) {
        assert_eq!(self.asked(), <[&str; 0]>::default());
    }

    pub fn update_hearing(&self, words: &[&str], mut hear: impl FnMut(&str)) -> Said {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        let wanted = Wanted::with(&words).unwrap();
        let mut lines = Vec::new();
        let mut heard = Heard {
            hear: |line: &str| {
                hear(line);
                lines.push(line.to_owned());
            },
            line: Vec::new(),
        };
        let done = self.installed().update(&wanted, &mut heard);
        Said { lines, done }
    }

    pub fn update(&self, words: &[&str]) -> Said {
        self.update_hearing(words, |_| {})
    }

    pub fn assert_refused(&self, words: &[&str], text: &str) {
        let before = self.installed_version();
        assert_eq!(self.update(words).refusal(), text);
        assert_eq!(self.installed_version(), before);
        self.assert_that_nothing_is_left();
    }

    pub fn assert_that_nothing_is_left(&self) {
        assert!(!self.at("of-the-user/update").exists());
        let apps: Vec<_> = fs::read_dir(self.at("Applications"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(apps, ["Hanji.app"]);
    }
}

impl Said {
    pub fn refusal(&self) -> String {
        self.done.as_ref().unwrap_err().to_string()
    }

    pub fn assert_done(&self) {
        assert_eq!(self.done.as_ref().unwrap(), &None);
    }
}

impl Drop for World {
    fn drop(&mut self) {
        run("/bin/chmod", &["-R", "u+rwx", text_of(&self.room)]);
        fs::remove_dir_all(&self.room).unwrap();
    }
}
