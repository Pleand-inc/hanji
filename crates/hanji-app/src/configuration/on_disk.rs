use std::collections::VecDeque;
use std::env;
use std::mem;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use hanji_configuration::loading::{FIRST_FILE, ReadFiles};
use hanji_configuration::offers;
use hanji_configuration::request::{Effect, FolderRequest, NotKept, Origin};
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::settings::NEW_TAB_FOLDER;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::view::View;
use hanji_lisp::{Data, NotALanguage};
use hanji_protocol::relay::RelayHost;

use crate::configuration::copy::KeptCopy;
use crate::configuration::folder::Folder;
use crate::configuration::log::ConfigurationLog;
use crate::configuration::watching::Watching;
use crate::used_folders::named_from_the_home;

#[derive(Debug)]
pub struct ConfigurationOnDisk {
    pub runtime: Runtime,
    home: PathBuf,
    folder: Folder,
    copy: KeptCopy,
    relay: Option<RelayHost>,
    log: ConfigurationLog,
    watching: Option<Watching>,
    failures: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Places {
    home: PathBuf,
    copy: KeptCopy,
    log: ConfigurationLog,
}

impl Places {
    #[must_use]
    pub fn in_the_home(home: &Path) -> Self {
        Self {
            home: home.to_owned(),
            copy: KeptCopy::in_the_home(home),
            log: ConfigurationLog::in_the_home(home),
        }
    }

    #[must_use]
    pub fn beside_the_records_in(folder_of_the_holder: &Path, home: &Path) -> Self {
        Self {
            home: home.to_owned(),
            copy: KeptCopy::beside_the_records_in(folder_of_the_holder),
            log: ConfigurationLog::beside_the_records_in(folder_of_the_holder),
        }
    }
}

impl ConfigurationOnDisk {
    pub fn start(
        (shipped, view): (Shipped, View),
        (places, uses_the_default): (Places, bool),
        now: Instant,
    ) -> Result<Self, NotALanguage> {
        let Places { home, copy, log } = places;
        let language = offers::language()?;
        let folder = Folder::of_the_user(&home);
        let named = |path: &Path| named_from_the_home(&path.to_string_lossy(), &home);
        let view = View {
            folder_of_the_configuration: named(&folder.root),
            first_file: named(&folder.path_of(FIRST_FILE)),
            ..view
        };
        let read_at = SystemTime::now();
        let user = if uses_the_default {
            None
        } else {
            folder.read(&language)
        };
        let asked = asked_in(user.as_ref());
        let start = if uses_the_default {
            Start::WithTheDefault
        } else {
            let copy = user.as_ref().and_then(|_| copy.read(&language));
            Start::With { user, copy }
        };
        let (watching, mut failures) = match Watching::start() {
            Ok(watching) => (Some(watching), Vec::new()),
            Err(cause) => (None, vec![cause.to_string()]),
        };
        let relay = copy.relay().unwrap_or_else(|cause| {
            failures.push(format!(
                "the relay of the configuration was not read: {cause}"
            ));
            None
        });
        let mut started = Self {
            relay,
            runtime: Runtime::of((language, shipped), view, start),
            home,
            folder,
            copy,
            log,
            watching,
            failures,
        };
        started.follow(&asked, (read_at, now));
        Ok(started)
    }

    #[must_use]
    pub fn home(&self) -> &Path {
        &self.home
    }

    #[must_use]
    pub fn watching(&self) -> Option<&Watching> {
        self.watching.as_ref()
    }

    pub fn failures(&mut self) -> Vec<String> {
        mem::take(&mut self.failures)
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        let reading = self
            .watching
            .as_ref()
            .and_then(|held| held.quiet.reads_at());
        reading.into_iter().chain(self.runtime.next_change()).min()
    }

    fn follow(&mut self, asked: &[String], times: (SystemTime, Instant)) {
        if let Some(watching) = &mut self.watching {
            let failures = watching.follow((&self.folder, asked), times);
            let texts = failures.iter().map(ToString::to_string);
            self.failures.extend(texts);
        }
    }

    fn read(&mut self, now: Instant) {
        let read_at = SystemTime::now();
        let user = self.folder.read(self.runtime.language());
        let asked = asked_in(user.as_ref());
        self.runtime.take_the_files(user);
        self.follow(&asked, (read_at, now));
    }

    pub fn read_as_the_other_window_does(&mut self, now: Instant) {
        if !self.runtime.is_the_default_chosen() {
            self.read(now);
        }
    }

    fn is_time_to_read(&mut self, now: Instant) -> bool {
        let Some(watching) = &mut self.watching else {
            return false;
        };
        if let Err(cause) = watching.take_the_changes(now) {
            self.failures.push(format!(
                "the changes of the configuration were not read: {cause}"
            ));
        }
        watching.quiet.is_time_to_read(now)
    }

    #[must_use]
    pub fn path_of_the_first_file(&self) -> PathBuf {
        self.folder.path_of(FIRST_FILE)
    }

    fn answer_of_the_folder(&mut self, request: &FolderRequest) -> Result<(), NotKept> {
        match request {
            FolderRequest::Keep { option, value } => self.folder.keep_an_option((option, value)),
            FolderRequest::StartIn(folder) => {
                let value = Data::Text(folder.clone());
                self.folder.keep_an_option((NEW_TAB_FOLDER, &value))
            }
            FolderRequest::MakeReady(_) => env::current_exe()
                .and_then(|program| self.folder.make_ready_for(&program))
                .map_err(|cause| {
                    self.failures.push(format!(
                        "the folder of the configuration was not made ready: {cause}"
                    ));
                    NotKept::NotSaved(cause.kind())
                }),
        }
    }

    #[must_use]
    pub const fn relay(&self) -> Option<&RelayHost> {
        self.relay.as_ref()
    }

    fn take_the_relay_in_force(&mut self) {
        self.relay = self.runtime.layers().options.host_of_the_relay();
        if let Err(cause) = self.copy.keep_the_relay(self.relay()) {
            self.failures.push(format!(
                "the relay of the configuration was not kept: {cause}"
            ));
        }
    }

    pub fn advance(&mut self, now: Instant) -> Vec<Effect> {
        if self.is_time_to_read(now) && !self.runtime.is_the_default_chosen() {
            self.read(now);
        }
        self.runtime.advance(now);
        let mut for_the_window = Vec::new();
        let mut left = VecDeque::from(self.runtime.effects());
        while let Some(effect) = left.pop_front() {
            match effect {
                Effect::AskTheFolder { question, request } => {
                    let answer = (question, self.answer_of_the_folder(&request));
                    self.runtime.take_the_answer_of_the_folder(answer, now);
                    left.extend(self.runtime.effects());
                }
                Effect::Log(text) => {
                    if let Err(cause) = self.log.write(SystemTime::now(), &text) {
                        self.failures.push(format!(
                            "the log of the configuration was not written: {cause}"
                        ));
                    }
                }
                Effect::ReadTheConfigurationAgain => self.read(now),
                Effect::CameIntoForce { origin, ref files } => {
                    if origin == Origin::User
                        && let Err(cause) = self.copy.keep(files)
                    {
                        self.failures.push(format!(
                            "the copy of the configuration was not kept: {cause}"
                        ));
                    }
                    if origin.is_of_the_person() {
                        self.take_the_relay_in_force();
                    }
                    for_the_window.push(effect);
                }
                Effect::Ask { .. }
                | Effect::Do(_)
                | Effect::DoInAMoment(_)
                | Effect::OpenAMenu { .. }
                | Effect::OpenTheFolderPanel { .. }
                | Effect::OpenTheMenuOfTheFonts { .. }
                | Effect::LetTheOtherWindowReadIt
                | Effect::TheExpressionEnded(_)
                | Effect::Tell(_) => for_the_window.push(effect),
            }
        }
        for_the_window
    }
}

fn asked_in(read: Option<&ReadFiles>) -> Vec<String> {
    read.map_or_default(|read| read.asked.clone())
}
