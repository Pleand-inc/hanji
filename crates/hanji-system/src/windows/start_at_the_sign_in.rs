use std::ffi::OsStr;
use std::io;
use std::path::Path;

use winsafe::{HKEY, RegistryValue, co};

use super::apart::line_of;
use crate::Failure;

const STARTS_OF_THE_USER: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StartAtTheSignIn {
    key: String,
    name: String,
    command: String,
}

fn refused(cause: co::ERROR) -> Failure {
    io::Error::from_raw_os_error(cause.raw().cast_signed()).into()
}

impl StartAtTheSignIn {
    pub fn of(name: &str, (program, words): (&Path, &[&OsStr])) -> Result<Self, Failure> {
        Ok(Self {
            key: STARTS_OF_THE_USER.to_owned(),
            name: name.to_owned(),
            command: line_of(program, words)?,
        })
    }

    fn command_there(&self) -> Result<Option<String>, Failure> {
        let read =
            HKEY::CURRENT_USER.RegGetValue(Some(&self.key), Some(&self.name), co::RRF::RT_REG_SZ);
        match read {
            Ok(RegistryValue::Sz(text)) => Ok(Some(text.trim_end_matches('\0').to_owned())),
            Ok(_) | Err(co::ERROR::FILE_NOT_FOUND) => Ok(None),
            Err(cause) => Err(refused(cause)),
        }
    }

    fn write(&self) -> Result<(), Failure> {
        HKEY::CURRENT_USER
            .RegSetKeyValue(
                Some(&self.key),
                Some(&self.name),
                RegistryValue::Sz(self.command.clone()),
            )
            .map_err(refused)
    }

    fn take_away(&self) -> Result<(), Failure> {
        HKEY::CURRENT_USER
            .RegOpenKeyEx(
                Some(&self.key),
                co::REG_OPTION::default(),
                co::KEY::SET_VALUE,
            )
            .and_then(|key| key.RegDeleteValue(Some(&self.name)))
            .map_err(refused)
    }

    pub fn is_wanted(&self, wanted: bool) -> Result<(), Failure> {
        let is_there = self.command_there()?.as_ref() == Some(&self.command);
        match (is_there, wanted) {
            (true, true) | (false, false) => Ok(()),
            (false, true) => self.write(),
            (true, false) => self.take_away(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct KeyOfATest {
        start: StartAtTheSignIn,
    }

    impl KeyOfATest {
        fn named(name: &str) -> Self {
            let program = Path::new(r"C:\Program Files\hanji\hanji.exe");
            let words = [OsStr::new("--start-the-holder")];
            let mut start = StartAtTheSignIn::of("hanji", (program, &words)).unwrap();
            start.key = format!(r"Software\test-of-hanji-{name}-{}", std::process::id());
            Self { start }
        }
    }

    impl Drop for KeyOfATest {
        fn drop(&mut self) {
            HKEY::CURRENT_USER
                .RegDeleteTree(Some(&self.start.key))
                .unwrap_or_else(drop);
        }
    }

    #[test]
    fn a_start_that_is_wanted_is_written_with_its_program_and_its_words() {
        let KeyOfATest { start } = &KeyOfATest::named("written");
        start.is_wanted(true).unwrap();
        let command = r#""C:\Program Files\hanji\hanji.exe" "--start-the-holder""#;
        assert_eq!(start.command_there().unwrap().as_deref(), Some(command));
    }

    fn start_of_another_program_beside(start: &StartAtTheSignIn) -> StartAtTheSignIn {
        let another = StartAtTheSignIn {
            command: "another".to_owned(),
            ..start.clone()
        };
        another.is_wanted(true).unwrap();
        another
    }

    #[test]
    fn a_start_of_another_program_is_replaced() {
        let KeyOfATest { start } = &KeyOfATest::named("replaced");
        start_of_another_program_beside(start);
        start.is_wanted(true).unwrap();
        assert_eq!(
            start.command_there().unwrap().as_ref(),
            Some(&start.command)
        );
    }

    #[test]
    fn a_start_that_is_wanted_no_more_is_taken_away() {
        let KeyOfATest { start } = &KeyOfATest::named("taken-away");
        start.is_wanted(true).unwrap();
        start.is_wanted(false).unwrap();
        assert_eq!(start.command_there().unwrap(), None);
    }

    #[test]
    fn a_start_of_another_program_is_not_taken_away() {
        let KeyOfATest { start } = &KeyOfATest::named("of-another");
        let another = start_of_another_program_beside(start);
        start.is_wanted(false).unwrap();
        assert_eq!(start.command_there().unwrap(), Some(another.command));
    }

    #[test]
    fn nothing_is_taken_away_where_nothing_is() {
        let KeyOfATest { start } = &KeyOfATest::named("nothing");
        start.is_wanted(false).unwrap();
        assert_eq!(start.command_there().unwrap(), None);
    }
}
