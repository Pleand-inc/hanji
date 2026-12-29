use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_protocol::relay::RelayHost;

use crate::records::content::{Content, Offered, Outcome, Save, Standing};
use crate::records::disk::Disk;
use crate::records::failure::Failure;
use crate::records::folder::trust_folder_in;
use crate::records::form::{Records, Unreadable};
use crate::records::relay::{bytes_of_the_relay, relay_in};

const RECORDS: &str = "records";
const RELAY: &str = "relay";
const HIGHEST_TAB_NUMBER: &str = "highest-tab-number";
const TRUST: &str = "trust";

#[derive(Debug)]
pub struct Shelf<D> {
    folder: PathBuf,
    disk: D,
    highest_on_disk: u64,
    unreadable_in_the_way: Vec<&'static str>,
}

#[derive(Debug)]
pub struct Found {
    pub records: Records,
    pub damage: Option<Damage>,
}

#[derive(Debug)]
pub struct Damage {
    pub why: Unreadable,
    pub set_aside: io::Result<String>,
}

impl Damage {
    pub(crate) fn standing(&self) -> Standing {
        match self.set_aside {
            Ok(_) => Standing::Saved,
            Err(_) => Standing::NotSaved,
        }
    }
}

impl<D: Disk> Shelf<D> {
    #[must_use]
    pub fn in_folder(folder: &Path, disk: D) -> Self {
        Self {
            folder: folder.to_path_buf(),
            disk,
            highest_on_disk: 0,
            unreadable_in_the_way: Vec::new(),
        }
    }

    pub fn read_records(&mut self) -> Found {
        self.highest_on_disk = self.highest_tab_number();
        let found = match self.records_in_their_file() {
            Ok(records) => Found {
                records,
                damage: None,
            },
            Err(why) => Found {
                records: Records::default(),
                damage: Some(self.keep_aside(RECORDS, why)),
            },
        };
        let highest_tab_number = found
            .records
            .highest_number_seen()
            .max(self.highest_on_disk);
        Found {
            records: Records {
                highest_tab_number,
                ..found.records
            },
            damage: found.damage,
        }
    }

    pub fn read_trust(&mut self) -> io::Result<Option<Vec<u8>>> {
        let path = self.path_of_the_trust();
        let before = with_the_trust_before(&path);
        let mut trust = self.disk.read(&before)?;
        if trust.is_some() {
            self.disk.rename(&before, &path).unwrap_or_else(drop);
        } else {
            trust = self.disk.read(&path)?;
        }
        Ok(trust.filter(|trust| !trust.is_empty()))
    }

    pub(crate) fn read_relay(&mut self) -> (Option<RelayHost>, Standing) {
        let path = self.path_of(RELAY);
        let read = self
            .disk
            .read(&path)
            .map_err(Unreadable::Refused)
            .and_then(|bytes| bytes.map_or(Ok(None), |bytes| relay_in(&bytes)));
        match read {
            Ok(relay) => (relay, Standing::Saved),
            Err(why) => (None, self.keep_aside(RELAY, why).standing()),
        }
    }

    pub(crate) fn save(&mut self, save: Save) -> Outcome {
        let kept = save.content.kept();
        match save.content {
            Content::Tabs(records) => {
                let mut set_aside = None;
                let result = self
                    .save_the_number(records.highest_number_seen())
                    .and_then(|()| self.clear_the_way_of(RECORDS))
                    .and_then(|name| {
                        set_aside = name;
                        self.save_as(RECORDS, records.into_bytes())
                    });
                Outcome {
                    kept,
                    result,
                    set_aside,
                }
            }
            Content::Relay(relay) => {
                let mut set_aside = None;
                let result = self.clear_the_way_of(RELAY).and_then(|name| {
                    set_aside = name;
                    self.save_as(RELAY, bytes_of_the_relay(relay))
                });
                Outcome {
                    kept,
                    result,
                    set_aside,
                }
            }
            Content::Trust(bytes) => Outcome {
                kept,
                result: match save.offered {
                    None => self.save_the_trust_in_force(&bytes),
                    Some(offered) => self.save_an_offer(&bytes, &offered),
                },
                set_aside: None,
            },
        }
    }

    pub(crate) fn disk(&mut self) -> &mut D {
        &mut self.disk
    }

    fn highest_tab_number(&mut self) -> u64 {
        let path = self.folder.join(HIGHEST_TAB_NUMBER);
        match self.disk.read(&path) {
            Ok(bytes) => number_in(&bytes.unwrap_or_default()),
            Err(_refused_like_one_that_is_gone) => 0,
        }
    }

    fn records_in_their_file(&mut self) -> Result<Records, Unreadable> {
        let bytes = self
            .disk
            .read(&self.path_of(RECORDS))
            .map_err(Unreadable::Refused)?;
        bytes.map_or_else(
            || Ok(Records::default()),
            |bytes| Records::from_bytes(&bytes),
        )
    }

    fn keep_aside(&mut self, file: &'static str, why: Unreadable) -> Damage {
        let set_aside = self.set_aside(file);
        if set_aside.is_err() {
            self.unreadable_in_the_way.push(file);
        }
        Damage { why, set_aside }
    }

    fn set_aside(&mut self, file: &str) -> io::Result<String> {
        let name = self.name_that_no_file_has_beside(file)?;
        self.disk
            .rename(&self.path_of(file), &self.folder.join(&name))?;
        Ok(name)
    }

    fn name_that_no_file_has_beside(&mut self, file: &str) -> io::Result<String> {
        let mut count = 1_u64;
        loop {
            let name = format!("{file}-set-aside-{count}.json");
            if self.disk.length(&self.folder.join(&name))?.is_none() {
                return Ok(name);
            }
            count = count.saturating_add(1);
        }
    }

    fn clear_the_way_of(&mut self, file: &str) -> Result<Option<String>, Failure> {
        if !self.unreadable_in_the_way.contains(&file) {
            return Ok(None);
        }
        let name = self.set_aside(file).map_err(Failure::InTheWay)?;
        self.unreadable_in_the_way
            .retain(|in_the_way| *in_the_way != file);
        Ok(Some(name))
    }

    fn save_the_number(&mut self, highest: u64) -> Result<(), Failure> {
        if highest <= self.highest_on_disk {
            return Ok(());
        }
        let path = self.folder.join(HIGHEST_TAB_NUMBER);
        self.replace(&path, format!("{highest}\n").as_bytes())?;
        self.highest_on_disk = highest;
        Ok(())
    }

    fn save_as(&mut self, file: &str, bytes: serde_json::Result<Vec<u8>>) -> Result<(), Failure> {
        self.replace(&self.path_of(file), &bytes.map_err(Failure::NotText)?)
    }

    fn save_the_trust_in_force(&mut self, bytes: &[u8]) -> Result<(), Failure> {
        let path = self.path_of_the_trust();
        self.replace(&path, bytes)?;
        let has_one_before = self
            .disk
            .length(&with_the_trust_before(&path))
            .map_err(Failure::PerhapsWritten)?
            .is_some();
        if has_one_before {
            self.drop_the_trust_before(&path)?;
        }
        Ok(())
    }

    fn save_an_offer(&mut self, bytes: &[u8], offered: &Offered) -> Result<(), Failure> {
        let path = self.path_of_the_trust();
        let before = with_the_trust_before(&path);
        self.lay_beside(&before, &offered.in_force.trust())?;
        self.move_beside_into(&before)?;
        self.lay_beside(&path, bytes)?;
        in_time(offered)?;
        self.move_beside_into(&path)?;
        self.keep_the_name_of(&path)
            .and_then(|()| in_time(offered))
            .or_else(|refusal| self.give_the_place_back((&before, &path), refusal))?;
        self.drop_the_trust_before(&path)
            .and_then(|()| in_time(offered))
            .or_else(|refusal| self.give_the_place_back((&beside(&path), &path), refusal))
    }

    fn drop_the_trust_before(&mut self, path: &Path) -> Result<(), Failure> {
        self.disk
            .rename(&with_the_trust_before(path), &beside(path))
            .map_err(Failure::PerhapsWritten)?;
        self.keep_the_name_of(path)
    }

    fn give_the_place_back(
        &mut self,
        (trust_before, path): (&Path, &Path),
        refusal: Failure,
    ) -> Result<(), Failure> {
        self.disk
            .rename(trust_before, path)
            .map_err(Failure::PerhapsWritten)?;
        self.keep_the_name_of(path)?;
        Err(match refusal {
            Failure::PerhapsWritten(cause) | Failure::NotWritten(cause) => {
                Failure::NotWritten(cause)
            }
            Failure::NotText(_)
            | Failure::TooLate
            | Failure::InTheWay(_)
            | Failure::TooMuchWaits
            | Failure::ThreadEnded
            | Failure::NotEndedInTime => refusal,
        })
    }

    fn replace(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        self.lay_beside(path, bytes)?;
        self.move_beside_into(path)?;
        self.keep_the_name_of(path)
    }

    fn lay_beside(&mut self, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        let beside = beside(path);
        self.disk
            .write(&beside, bytes)
            .and_then(|()| self.disk.synchronise(&beside))
            .map_err(Failure::NotWritten)
    }

    fn move_beside_into(&mut self, path: &Path) -> Result<(), Failure> {
        self.disk
            .rename(&beside(path), path)
            .map_err(Failure::NotWritten)
    }

    fn keep_the_name_of(&mut self, path: &Path) -> Result<(), Failure> {
        path.parent()
            .map_or(Ok(()), |folder| self.disk.synchronise(folder))
            .map_err(Failure::PerhapsWritten)
    }

    fn path_of(&self, file: &str) -> PathBuf {
        self.folder.join(file).with_added_extension("json")
    }

    fn path_of_the_trust(&self) -> PathBuf {
        trust_folder_in(&self.folder).join(TRUST)
    }
}

fn beside(path: &Path) -> PathBuf {
    path.with_added_extension("new")
}

fn with_the_trust_before(path: &Path) -> PathBuf {
    path.with_added_extension("before")
}

fn in_time(offered: &Offered) -> Result<(), Failure> {
    if Instant::now() < offered.not_after {
        Ok(())
    } else {
        Err(Failure::TooLate)
    }
}

fn number_in(bytes: &[u8]) -> u64 {
    String::from_utf8_lossy(bytes).trim().parse().unwrap_or(0)
}
