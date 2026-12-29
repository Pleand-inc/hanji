use hanji_lisp::{Content, Kind, MOST_BYTES_IN_A_FILE, MOST_BYTES_IN_ALL_FILES, MOST_FILES, Place};

use crate::complaint::Complaint;
use crate::lines::application::{LinesJudgedAlone, LinesTogether, looks_named_in};
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::{Act, MeantLine, Names, ValueOfAToken};
use crate::shipped::Shipped;

pub const FILE_OF_THE_LINES: &str = "hanjirc";
const FOLDER_OF_THE_LOOKS: &str = "looks/";

#[derive(Clone, PartialEq, Debug)]
enum NotTaken {
    NotThere(String),
    InNoLine(Box<LeftOut>),
}

type TakenText = Result<String, NotTaken>;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct FilesOfLines {
    file: Option<TakenText>,
    looks: Vec<(String, TakenText)>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct JudgedLines {
    file: LinesJudgedAlone,
    looks: Vec<(String, Result<LinesJudgedAlone, String>)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Room {
    files: usize,
    bytes: usize,
}

fn file_of_the_look(name: &str) -> String {
    format!("{FOLDER_OF_THE_LOOKS}{name}")
}

fn start_of(file: &str) -> Place {
    Place {
        file: file.to_owned(),
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 1,
    }
}

fn past_the_limit(file: &str, limit: &str) -> NotTaken {
    let message = format!("{file} passes the limit of {limit}, so no line of it is applied");
    let complaint = Complaint::new(Kind::Read, message)
        .expecting(format!("at most {limit}"))
        .finding("more");
    NotTaken::InNoLine(LeftOut::at(&start_of(file), complaint))
}

fn counted(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn no_text((file, before): (&str, &[u8])) -> NotTaken {
    let before = String::from_utf8_lossy(before);
    let line = counted(before.split('\n').count());
    let last_row = before.rsplit('\n').next().unwrap_or_default();
    let column = counted(last_row.chars().count()).saturating_add(1);
    let place = Place {
        file: file.to_owned(),
        line,
        column,
        end_line: line,
        end_column: column,
    };
    let message = format!("{file} is no UTF-8 text, so no line of it is applied");
    let complaint = Complaint::new(Kind::Read, message)
        .expecting("text in UTF-8")
        .finding("a byte that is no part of a character");
    NotTaken::InNoLine(LeftOut::at(&place, complaint))
}

fn not_there((file, why): (&str, &str)) -> Complaint {
    Complaint::new(Kind::File, format!("the file {file} {why}"))
        .expecting(format!("a file {file} that can be read"))
        .finding("none")
}

impl Room {
    #[must_use]
    pub fn beside(held: &[(String, Vec<u8>)]) -> Self {
        let bytes = held.iter().map(|(_, bytes)| bytes.len()).sum();
        Self {
            files: MOST_FILES.saturating_sub(held.len()),
            bytes: MOST_BYTES_IN_ALL_FILES.saturating_sub(bytes),
        }
    }

    fn take(&mut self, file: &str, content: Content) -> TakenText {
        let bytes = match content {
            Content::Missing => return Err(NotTaken::NotThere("does not exist".to_owned())),
            Content::NotRead(cause) => {
                return Err(NotTaken::NotThere(format!("was not read: {cause}")));
            }
            Content::Bytes(bytes) if bytes.len() <= MOST_BYTES_IN_A_FILE => bytes,
            Content::Bytes(_) | Content::TooLarge => {
                return Err(past_the_limit(file, "1 MiB in one file"));
            }
        };
        if self.files == 0 {
            return Err(past_the_limit(file, &format!("{MOST_FILES} files")));
        }
        if bytes.len() > self.bytes {
            return Err(past_the_limit(file, "4 MiB in all files"));
        }
        self.files -= 1;
        self.bytes -= bytes.len();
        match str::from_utf8(&bytes) {
            Ok(text) => Ok(text.to_owned()),
            Err(cause) => {
                let before = bytes.get(..cause.valid_up_to()).unwrap_or_default();
                Err(no_text((file, before)))
            }
        }
    }
}

impl FilesOfLines {
    #[must_use]
    pub fn read(mut room: Room, mut content_of: impl FnMut(&str) -> Content) -> Self {
        let file = room.take(FILE_OF_THE_LINES, content_of(FILE_OF_THE_LINES));
        let mut looks: Vec<(String, TakenText)> = Vec::new();
        for name in file.as_ref().map_or_default(|text| looks_named_in(text)) {
            if looks.iter().any(|(read, _)| *read == name) {
                continue;
            }
            let path = file_of_the_look(&name);
            let taken = room.take(&path, content_of(&path));
            let is_there = !matches!(taken, Err(NotTaken::NotThere(_)));
            looks.push((name, taken));
            if is_there {
                break;
            }
        }
        Self {
            file: Some(file),
            looks,
        }
    }

    #[must_use]
    pub fn judged(&self, shipped: &Shipped) -> JudgedLines {
        let Some(file) = &self.file else {
            return JudgedLines::default();
        };
        let names = Names::of(shipped);
        let alone = |(file, taken): (&str, &TakenText)| match taken {
            Ok(text) => Ok(LinesJudgedAlone::of((file, text), &names)),
            Err(NotTaken::InNoLine(left_out)) => Ok(LinesJudgedAlone::of_a_file_that_is_not_taken(
                left_out.clone(),
            )),
            Err(NotTaken::NotThere(why)) => Err(why.clone()),
        };
        let looks = self.looks.iter();
        JudgedLines {
            file: alone((FILE_OF_THE_LINES, file)).unwrap_or_else(|why| {
                let complaint = not_there((FILE_OF_THE_LINES, &why));
                let left_out = LeftOut::at(&start_of(FILE_OF_THE_LINES), complaint);
                LinesJudgedAlone::of_a_file_that_is_not_taken(left_out)
            }),
            looks: looks
                .map(|(name, taken)| (name.clone(), alone((&file_of_the_look(name), taken))))
                .collect(),
        }
    }
}

impl JudgedLines {
    fn look_named(&self, name: &str) -> Option<&Result<LinesJudgedAlone, String>> {
        let mut looks = self.looks.iter();
        looks.find(|(held, _)| held == name).map(|(_, look)| look)
    }

    fn check_that_the_look_is_there(&self, line: &MeantLine) -> Result<(), Box<LeftOut>> {
        if let Act::NamesALook { name } = &line.act
            && let Some(Err(why)) = self.look_named(name)
        {
            let complaint = not_there((&file_of_the_look(name), why));
            return Err(LeftOut::at(&line.named_at, complaint));
        }
        Ok(())
    }

    #[must_use]
    pub fn together(
        &self,
        check: impl Fn(&MeantLine) -> Result<(), Box<LeftOut>>,
    ) -> LinesTogether {
        let lines = self.file.clone().together(|line| {
            self.check_that_the_look_is_there(line)?;
            check(line)
        });
        match lines.look().and_then(|name| self.look_named(name)) {
            Some(Ok(look)) => lines.over(look.clone(), check),
            Some(Err(_)) | None => lines,
        }
    }

    #[must_use]
    pub fn tokens(&self) -> Vec<(String, ValueOfAToken)> {
        let lines = self.together(|_| Ok(()));
        let tokens = lines.applied().filter_map(|line| match &line.act {
            Act::SetsAToken { name, value } => Some((name.clone(), value.clone())),
            Act::SetsAnOption { .. }
            | Act::SetsAColor { .. }
            | Act::Binds { .. }
            | Act::Unbinds { .. }
            | Act::NamesALook { .. } => None,
        });
        tokens.collect()
    }
}
