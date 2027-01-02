use std::collections::HashMap;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use hanji_configuration::pipe::order::Notification;
use hanji_configuration::pipe::told::{Allowed, Answer};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager,
};
use windows::core::{Error, HSTRING};
use winsafe::{HKEY, RegistryValue, co};

use crate::picture_of_the_notifications::put_into;
use crate::said::Said;
use crate::toast::document_of;

pub const IDENTITY_OF_HANJI: &str = "kr.co.salesmaker.hanji";
pub const NAME_OF_HANJI: &str = "hanji";
pub const VALUE_OF_THE_NAME: &str = "DisplayName";
pub const VALUE_OF_THE_ICON: &str = "IconUri";

#[derive(Debug)]
pub enum Failure {
    NotInTheRegistry(co::ERROR),
    NoPicture(io::Error),
    NoTextForThePath(PathBuf),
    Refused(Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInTheRegistry(cause) => {
                write!(formatter, "the registry took no value: {cause}")
            }
            Self::NoPicture(cause) => {
                write!(
                    formatter,
                    "the picture of the notifications was not written: {cause}"
                )
            }
            Self::NoTextForThePath(file) => {
                write!(
                    formatter,
                    "no text of the registry is the path {}",
                    file.display()
                )
            }
            Self::Refused(cause) => write!(formatter, "Windows refused a notification: {cause}"),
        }
    }
}

impl From<co::ERROR> for Failure {
    fn from(cause: co::ERROR) -> Self {
        Self::NotInTheRegistry(cause)
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NoPicture(cause)
    }
}

impl From<Error> for Failure {
    fn from(cause: Error) -> Self {
        Self::Refused(cause)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Whose {
    pub identity: String,
    pub run: String,
    pub folder_of_the_picture: Option<PathBuf>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Errand {
    TellWhatIsAllowed,
    Give(Notification),
    TakeAway(u32),
    End,
}

pub struct Notifier {
    errands: Sender<Errand>,
    thread: Option<JoinHandle<()>>,
}

struct Given {
    whose: Whose,
    kept: HashMap<u32, ToastNotification>,
    to_the_app: Sender<Vec<u8>>,
}

#[must_use]
pub fn key_of(identity: &str) -> String {
    format!("Software\\Classes\\AppUserModelId\\{identity}")
}

#[must_use]
pub fn allowed_by(setting: Option<NotificationSetting>) -> Allowed {
    let is_turned_off = setting.is_some_and(|setting| setting != NotificationSetting::Enabled);
    if is_turned_off {
        Allowed::Nothing
    } else {
        Allowed::NotificationsAndMarks
    }
}

impl Notifier {
    #[must_use]
    pub fn start(whose: Whose, to_the_app: Sender<Vec<u8>>) -> Self {
        let (errands, coming) = mpsc::channel();
        let given = Given {
            whose,
            kept: HashMap::new(),
            to_the_app,
        };
        let thread = thread::spawn(move || given.serve(&coming));
        Self {
            errands,
            thread: Some(thread),
        }
    }

    #[must_use]
    pub fn line(&self) -> Sender<Errand> {
        self.errands.clone()
    }
}

impl Drop for Notifier {
    fn drop(&mut self) {
        self.errands.send(Errand::End).unwrap_or_else(drop);
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap_or_else(drop);
        }
    }
}

impl Given {
    fn serve(mut self, errands: &Receiver<Errand>) {
        self.take_everything_away().unwrap_or_else(drop);
        for errand in errands {
            match errand {
                Errand::TellWhatIsAllowed => {
                    let allowed = self.allowed_now().unwrap_or(Allowed::Nothing);
                    self.say(&Said::WhatIsAllowed(allowed));
                }
                Errand::Give(notification) => {
                    let is_done = self.give(&notification).is_ok();
                    let number = notification.number;
                    self.say(&Said::TheNotificationWasGiven(Answer { number, is_done }));
                }
                Errand::TakeAway(number) => self.take_away(number).unwrap_or_else(drop),
                Errand::End => break,
            }
        }
        self.take_away_what_this_run_gave().unwrap_or_else(drop);
    }

    fn say(&self, said: &Said) {
        if let Ok(message) = said.message() {
            self.to_the_app.send(message).unwrap_or_else(drop);
        }
    }

    fn identity(&self) -> HSTRING {
        HSTRING::from(self.whose.identity.as_str())
    }

    fn run(&self) -> HSTRING {
        HSTRING::from(self.whose.run.as_str())
    }

    fn allowed_now(&self) -> Result<Allowed, Failure> {
        let (key, _) = HKEY::CURRENT_USER.RegCreateKeyEx(
            &key_of(&self.whose.identity),
            None,
            co::REG_OPTION::NON_VOLATILE,
            co::KEY::SET_VALUE,
            None,
        )?;
        key.RegSetValueEx(
            Some(VALUE_OF_THE_NAME),
            RegistryValue::Sz(NAME_OF_HANJI.to_owned()),
        )?;
        self.put_the_icon_beside_the_name(&key).unwrap_or_else(drop);
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&self.identity())?;
        Ok(allowed_by(notifier.Setting().ok()))
    }

    fn put_the_icon_beside_the_name(&self, key: &HKEY) -> Result<(), Failure> {
        let Some(folder) = &self.whose.folder_of_the_picture else {
            return Ok(());
        };
        let file = put_into(folder)?;
        let path = file
            .to_str()
            .ok_or_else(|| Failure::NoTextForThePath(file.clone()))?;
        Ok(key.RegSetValueEx(Some(VALUE_OF_THE_ICON), RegistryValue::Sz(path.to_owned()))?)
    }

    fn give(&mut self, notification: &Notification) -> Result<(), Failure> {
        let document = XmlDocument::new()?;
        document.LoadXml(&HSTRING::from(document_of(notification)))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        let number = notification.number;
        toast.SetTag(&HSTRING::from(number.to_string()))?;
        toast.SetGroup(&self.run())?;
        let to_the_app = self.to_the_app.clone();
        toast.Activated(&TypedEventHandler::new(move |_, _| {
            if let Ok(message) = Said::TheNotificationWasClicked(number).message() {
                to_the_app.send(message).unwrap_or_else(drop);
            }
            Ok(())
        }))?;
        ToastNotificationManager::CreateToastNotifierWithId(&self.identity())?.Show(&toast)?;
        self.kept.insert(number, toast);
        Ok(())
    }

    fn take_away(&mut self, number: u32) -> Result<(), Failure> {
        self.kept.remove(&number);
        let tag = HSTRING::from(number.to_string());
        let history = ToastNotificationManager::History()?;
        Ok(history.RemoveGroupedTagWithId(&tag, &self.run(), &self.identity())?)
    }

    fn take_everything_away(&self) -> Result<(), Failure> {
        Ok(ToastNotificationManager::History()?.ClearWithId(&self.identity())?)
    }

    fn take_away_what_this_run_gave(&mut self) -> Result<(), Failure> {
        self.kept.clear();
        let history = ToastNotificationManager::History()?;
        Ok(history.RemoveGroupWithId(&self.run(), &self.identity())?)
    }
}
