use std::collections::TryReserveError;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::ops::Range;
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::Path;

const FORM_WITHOUT_TEXTS: u32 = 1;
const FORM_WITHOUT_REPORTED_SESSIONS: u32 = 2;
const FORM_WITHOUT_THE_QUICK_SHELL: u32 = 3;
const PRESENT_FORM: u32 = 4;
const NAME: &str = "handover-state";
const FOR_ITS_USER_ALONE: u32 = 0o600;
const BYTES_OF_THE_CHECK: u64 = 8;
const MOST_READ_AT_ONCE: usize = 16_384;
const FIRST_OF_THE_CHECK: u64 = 0xcbf2_9ce4_8422_2325;
const FACTOR_OF_THE_CHECK: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    WithoutTexts,
    WithoutReportedSessions,
    WithoutTheQuickShell,
    Present,
}

impl Form {
    fn numbered(number: u32) -> Result<Self, Unread> {
        match number {
            FORM_WITHOUT_TEXTS => Ok(Self::WithoutTexts),
            FORM_WITHOUT_REPORTED_SESSIONS => Ok(Self::WithoutReportedSessions),
            FORM_WITHOUT_THE_QUICK_SHELL => Ok(Self::WithoutTheQuickShell),
            PRESENT_FORM => Ok(Self::Present),
            _ => Err(Unread::OfAnotherForm(number)),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TerminalInTheState {
    pub number: u64,
    pub process: i32,
    pub folder: String,
    pub columns: u16,
    pub rows: u16,
    pub bytes_of_the_screen: u64,
}

#[derive(Debug)]
pub enum Unread {
    OfAnotherForm(u32),
    Damaged,
    Refused(io::Error),
    NoMemory(TryReserveError),
}

impl fmt::Display for Unread {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OfAnotherForm(form) => write!(formatter, "it has the form {form}"),
            Self::Damaged => formatter.write_str("it is damaged"),
            Self::Refused(cause) => write!(formatter, "it was refused: {cause}"),
            Self::NoMemory(cause) => write!(formatter, "it has no room in memory: {cause}"),
        }
    }
}

fn length_of(bytes: &[u8]) -> io::Result<u64> {
    u64::try_from(bytes.len()).map_err(io::Error::other)
}

fn check_of(head: &[u8], shared: &[u8]) -> u64 {
    head.iter()
        .chain(shared)
        .fold(FIRST_OF_THE_CHECK, |check, byte| {
            (check ^ u64::from(*byte)).wrapping_mul(FACTOR_OF_THE_CHECK)
        })
}

fn head_of(terminals: &[TerminalInTheState]) -> io::Result<Vec<u8>> {
    let mut head = PRESENT_FORM.to_le_bytes().to_vec();
    let count = u32::try_from(terminals.len()).map_err(io::Error::other)?;
    head.extend(count.to_le_bytes());
    for terminal in terminals {
        let folder = terminal.folder.as_bytes();
        let length = u32::try_from(folder.len()).map_err(io::Error::other)?;
        head.extend(terminal.number.to_le_bytes());
        head.extend(terminal.process.to_le_bytes());
        head.extend(length.to_le_bytes());
        head.extend(folder);
        head.extend(terminal.columns.to_le_bytes());
        head.extend(terminal.rows.to_le_bytes());
        head.extend(terminal.bytes_of_the_screen.to_le_bytes());
    }
    Ok(head)
}

#[derive(Debug)]
pub struct StateToWrite {
    file: File,
    terminals: Vec<TerminalInTheState>,
    screens_written: usize,
    end_of_the_screens: u64,
}

fn file_without_a_name_in(folder: &Path) -> io::Result<File> {
    let path = folder.join(NAME);
    match fs::remove_file(&path) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(cause),
        Ok(()) | Err(_) => {}
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(FOR_ITS_USER_ALONE)
        .open(&path)?;
    fs::remove_file(&path)?;
    Ok(file)
}

impl StateToWrite {
    pub fn begin_in(folder: &Path, terminals: Vec<TerminalInTheState>) -> io::Result<Self> {
        Ok(Self {
            file: file_without_a_name_in(folder)?,
            end_of_the_screens: length_of(&head_of(&terminals)?)?,
            terminals,
            screens_written: 0,
        })
    }

    pub fn file(&self) -> &File {
        &self.file
    }

    pub fn terminal_of_the_next_screen(&self) -> Option<u64> {
        self.terminals
            .get(self.screens_written)
            .map(|terminal| terminal.number)
    }

    pub fn add_a_screen(&mut self, screen: &[u8]) -> io::Result<()> {
        let length = length_of(screen)?;
        self.file.write_all_at(screen, self.end_of_the_screens)?;
        self.end_of_the_screens += length;
        if let Some(terminal) = self.terminals.get_mut(self.screens_written) {
            terminal.bytes_of_the_screen = length;
        }
        self.screens_written += 1;
        Ok(())
    }

    pub fn end_with(&self, shared: &[u8]) -> io::Result<()> {
        let head = head_of(&self.terminals)?;
        let check = check_of(&head, shared);
        let after_the_shared_part = self.end_of_the_screens + length_of(shared)?;
        self.file.set_len(self.end_of_the_screens)?;
        self.file.write_all_at(shared, self.end_of_the_screens)?;
        self.file
            .write_all_at(&check.to_le_bytes(), after_the_shared_part)?;
        self.file.write_all_at(&head, 0)
    }
}

fn bytes_in(file: &File, place: Range<u64>) -> Result<Vec<u8>, Unread> {
    let count = usize::try_from(place.end - place.start)
        .map_err(io::Error::other)
        .map_err(Unread::Refused)?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(count).map_err(Unread::NoMemory)?;
    let mut read_at_once = [0; MOST_READ_AT_ONCE];
    while bytes.len() < count {
        let wanted = MOST_READ_AT_ONCE.min(count - bytes.len());
        let read = read_at_once.get_mut(..wanted).unwrap_or_default();
        let passed = u64::try_from(bytes.len())
            .map_err(io::Error::other)
            .map_err(Unread::Refused)?;
        file.read_exact_at(read, place.start + passed)
            .map_err(Unread::Refused)?;
        bytes.extend_from_slice(read);
    }
    Ok(bytes)
}

#[derive(Debug)]
struct Reader {
    file: File,
    at: u64,
    length: u64,
}

impl Reader {
    fn passes(&mut self, count: u64) -> Result<Range<u64>, Unread> {
        let begin = self.at;
        let end = begin
            .checked_add(count)
            .filter(|end| *end <= self.length)
            .ok_or(Unread::Damaged)?;
        self.at = end;
        Ok(begin..end)
    }

    fn bytes(&mut self, count: u64) -> Result<Vec<u8>, Unread> {
        let place = self.passes(count)?;
        bytes_in(&self.file, place)
    }

    fn array<const COUNT: usize>(&mut self) -> Result<[u8; COUNT], Unread> {
        let count = u64::try_from(COUNT)
            .map_err(io::Error::other)
            .map_err(Unread::Refused)?;
        self.bytes(count)?
            .first_chunk()
            .copied()
            .ok_or(Unread::Damaged)
    }

    fn terminal(&mut self) -> Result<TerminalInTheState, Unread> {
        let number = u64::from_le_bytes(self.array()?);
        let process = i32::from_le_bytes(self.array()?);
        let length = u32::from_le_bytes(self.array()?);
        let folder = self.bytes(length.into())?;
        Ok(TerminalInTheState {
            number,
            process,
            folder: String::from_utf8_lossy(&folder).into_owned(),
            columns: u16::from_le_bytes(self.array()?),
            rows: u16::from_le_bytes(self.array()?),
            bytes_of_the_screen: u64::from_le_bytes(self.array()?),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlaceOfAScreen {
    pub terminal: u64,
    bytes: Range<u64>,
}

impl PlaceOfAScreen {
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

#[derive(Debug)]
pub struct StateToRead {
    file: File,
    pub form: Form,
    pub screens: Vec<PlaceOfAScreen>,
    pub shared: Vec<u8>,
}

impl StateToRead {
    pub fn of(file: File) -> Result<Self, Unread> {
        let length = file.metadata().map_err(Unread::Refused)?.len();
        let mut reader = Reader {
            file,
            at: 0,
            length,
        };
        let form = Form::numbered(u32::from_le_bytes(reader.array()?))?;
        let count = u32::from_le_bytes(reader.array()?);
        let terminals = (0..count)
            .map(|_| reader.terminal())
            .collect::<Result<Vec<_>, _>>()?;
        let head = bytes_in(&reader.file, 0..reader.at)?;
        let screens = terminals
            .iter()
            .map(|terminal| {
                Ok(PlaceOfAScreen {
                    terminal: terminal.number,
                    bytes: reader.passes(terminal.bytes_of_the_screen)?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let rest = (reader.length - reader.at)
            .checked_sub(BYTES_OF_THE_CHECK)
            .ok_or(Unread::Damaged)?;
        let shared = reader.bytes(rest)?;
        if u64::from_le_bytes(reader.array()?) != check_of(&head, &shared) {
            return Err(Unread::Damaged);
        }
        Ok(Self {
            file: reader.file,
            form,
            screens,
            shared,
        })
    }

    pub fn screen_at(&self, place: &PlaceOfAScreen) -> Result<Vec<u8>, Unread> {
        bytes_in(&self.file, place.bytes.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::os::unix::fs::FileExt;
    use std::path::PathBuf;
    use std::process;

    use super::{
        FORM_WITHOUT_REPORTED_SESSIONS, FORM_WITHOUT_TEXTS, FORM_WITHOUT_THE_QUICK_SHELL, Form,
        StateToRead, StateToWrite, TerminalInTheState, Unread, check_of, head_of,
    };

    struct Folder(PathBuf);

    impl Folder {
        fn named(name: &str) -> Self {
            let path = env::temp_dir().join(format!("hf-{}-{name}", process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn state(&self) -> StateToWrite {
            let terminals = [(1, "/tmp"), (2, "/Users/ada/\u{d55c}")]
                .map(|(number, folder)| TerminalInTheState {
                    number,
                    process: 7,
                    folder: folder.to_owned(),
                    columns: 80,
                    rows: 24,
                    bytes_of_the_screen: 0,
                })
                .to_vec();
            let mut state = StateToWrite::begin_in(&self.0, terminals).unwrap();
            assert_eq!(state.terminal_of_the_next_screen(), Some(1));
            state.add_a_screen(b"first").unwrap();
            state.add_a_screen(b"").unwrap();
            assert_eq!(state.terminal_of_the_next_screen(), None);
            state
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap_or_default();
        }
    }

    fn read(state: &StateToWrite) -> Result<StateToRead, Unread> {
        StateToRead::of(state.file().try_clone().unwrap())
    }

    #[test]
    fn a_state_is_read_as_it_was_written_last() {
        let folder = Folder::named("last");
        let state = folder.state();
        state.end_with(b"a longer shared part").unwrap();
        state.end_with(b"shared").unwrap();
        let read = read(&state).unwrap();
        let screens = read
            .screens
            .iter()
            .map(|place| (place.terminal, read.screen_at(place).unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(screens, [(1, b"first".to_vec()), (2, Vec::new())]);
        assert_eq!(read.shared, b"shared");
        assert_eq!(read.form, Form::Present);
    }

    #[test]
    fn a_state_of_an_older_form_is_read_as_one_of_that_form() {
        let folder = Folder::named("before");
        for (number, form) in [
            (FORM_WITHOUT_TEXTS, Form::WithoutTexts),
            (
                FORM_WITHOUT_REPORTED_SESSIONS,
                Form::WithoutReportedSessions,
            ),
            (FORM_WITHOUT_THE_QUICK_SHELL, Form::WithoutTheQuickShell),
        ] {
            let state = folder.state();
            state.end_with(b"shared").unwrap();
            let number = number.to_le_bytes();
            let head_after_the_form = head_of(&state.terminals).unwrap().split_off(number.len());
            let head = [number.as_slice(), &head_after_the_form].concat();
            let end = state.file().metadata().unwrap().len();
            state.file().write_all_at(&number, 0).unwrap();
            state
                .file()
                .write_all_at(&check_of(&head, b"shared").to_le_bytes(), end - 8)
                .unwrap();
            let read = read(&state).unwrap();
            assert_eq!(read.form, form);
            assert_eq!(read.shared, b"shared");
        }
    }

    #[test]
    fn its_file_has_no_name_in_the_folder() {
        let folder = Folder::named("nameless");
        let state = folder.state();
        state.end_with(b"shared").unwrap();
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 0);
    }

    #[test]
    fn a_state_of_another_form_is_told_from_one_that_is_damaged() {
        let folder = Folder::named("form");
        let state = folder.state();
        state.end_with(b"shared").unwrap();
        state.file().write_all_at(&9_u32.to_le_bytes(), 0).unwrap();
        assert!(matches!(read(&state), Err(Unread::OfAnotherForm(9))));
    }

    #[test]
    fn a_change_of_the_shared_part_or_of_the_head_is_found() {
        let folder = Folder::named("damage");
        let state = folder.state();
        state.end_with(b"shared").unwrap();
        let length = state.file().metadata().unwrap().len();
        for place in [9, length - 10, length - 1] {
            let mut before = [0];
            state.file().read_exact_at(&mut before, place).unwrap();
            state.file().write_all_at(&[!before[0]], place).unwrap();
            assert!(matches!(read(&state), Err(Unread::Damaged)), "{place}");
            state.file().write_all_at(&before, place).unwrap();
        }
        state.file().set_len(length - 1).unwrap();
        assert!(read(&state).is_err());
    }
}
