use hanji_lisp::{
    Call, Content, Data, Failure, Kind, Language, Loading, Place, Reading, Reply, Span, Turn,
};

use crate::complaint::Complaint;
use crate::declared_example::raise_each_side_to_a_point;
use crate::definitions::Definitions;
use crate::layers::Layer;
use crate::lines::files::{FILE_OF_THE_LINES, FilesOfLines, JudgedLines, Room};
use crate::shipped::{ClaudeCommands, Shipped};

pub const FIRST_FILE: &str = "init.scm";
pub const FILE_OF_THE_SETTINGS: &str = "settings.scm";

#[derive(Debug)]
pub struct ReadFiles {
    pub asked: Vec<String>,
    pub held: Vec<(String, Vec<u8>)>,
    pub loading: Result<Box<Loading>, Vec<Failure>>,
    pub lines: Box<FilesOfLines>,
}

impl ReadFiles {
    pub fn read(language: &Language, content_of: impl FnMut(&str) -> Content) -> Self {
        Self::read_from(Reading::starting_at(language, FIRST_FILE), content_of)
    }

    pub fn of_the_user(
        language: &Language,
        is_there: impl Fn(&str) -> bool,
        mut content_of: impl FnMut(&str) -> Content,
    ) -> Option<Self> {
        let starting_at = |file: &str| Some(Reading::starting_at(language, file));
        let reading = match (is_there(FIRST_FILE), is_there(FILE_OF_THE_SETTINGS)) {
            (true, true) => {
                starting_at(FIRST_FILE).map(|reading| reading.ending_with(FILE_OF_THE_SETTINGS))
            }
            (true, false) => starting_at(FIRST_FILE),
            (false, true) => starting_at(FILE_OF_THE_SETTINGS),
            (false, false) => None,
        };
        let has_lines = is_there(FILE_OF_THE_LINES);
        let read = reading.map(|reading| Self::read_from(reading, &mut content_of));
        if has_lines {
            let read = read.unwrap_or_else(|| Self::without_a_file(language));
            Some(read.with_the_lines(content_of))
        } else {
            read
        }
    }

    fn without_a_file(language: &Language) -> Self {
        let empty = Self::read(language, |_| Content::Bytes(Vec::new()));
        Self {
            asked: Vec::new(),
            held: Vec::new(),
            ..empty
        }
    }

    fn with_the_lines(mut self, mut content_of: impl FnMut(&str) -> Content) -> Self {
        let room = Room::beside(&self.held);
        let lines = FilesOfLines::read(room, |name| {
            let content = content_of(name);
            self.asked.push(name.to_owned());
            if let Content::Bytes(bytes) = &content {
                self.held.push((name.to_owned(), bytes.clone()));
            }
            content
        });
        self.lines = Box::new(lines);
        self
    }

    fn read_from(mut reading: Reading, mut content_of: impl FnMut(&str) -> Content) -> Self {
        let mut held = Vec::new();
        while let Some(name) = reading.wanted().map(str::to_owned) {
            let content = content_of(&name);
            if let Content::Bytes(bytes) = &content {
                held.push((name, bytes.clone()));
            }
            reading.give(content);
        }
        Self {
            asked: reading.files(),
            held,
            loading: reading.end().map(Box::new),
            lines: Box::default(),
        }
    }

    #[must_use]
    pub fn of_the_default(language: &Language, shipped: &Shipped) -> Self {
        Self::read(language, |name| shipped.content_of(name))
    }

    pub(super) fn of_the_default_with(
        lines: &JudgedLines,
        (language, shipped): (&Language, &Shipped),
    ) -> Self {
        let shipped = shipped.clone().with_the_tokens(&lines.tokens());
        Self::of_the_default(language, &shipped)
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    pub text: String,
    pub place: Place,
}

#[must_use]
pub fn list_of(words: &[String]) -> Data {
    Data::List(words.iter().cloned().map(Data::Text).collect())
}

#[must_use]
pub fn text_said_in(call: &Call) -> String {
    match call.arguments.first().map(|argument| &argument.data) {
        Some(Data::Text(text)) => text.clone(),
        Some(_) | None => String::new(),
    }
}

#[derive(Debug)]
pub struct LoadingLayer {
    loading: Box<Loading>,
    definitions: Definitions,
    claude: ClaudeCommands,
    first_place_of_a_duplicate: Option<Place>,
    is_of_the_default: bool,
}

#[derive(Debug)]
pub enum LoadingStep {
    GoesOn(Box<LoadingLayer>),
    Loaded(Box<Layer>),
    Failed(Failure),
}

impl LoadingLayer {
    #[must_use]
    pub fn of(loading: Box<Loading>, claude: ClaudeCommands) -> Self {
        Self {
            loading,
            definitions: Definitions::default(),
            claude,
            first_place_of_a_duplicate: None,
            is_of_the_default: false,
        }
    }

    #[must_use]
    pub fn of_the_default(loading: Box<Loading>, claude: ClaudeCommands) -> Self {
        Self {
            is_of_the_default: true,
            ..Self::of(loading, claude)
        }
    }

    fn with_the_first_place(self, failure: Failure) -> Failure {
        let first = self.first_place_of_a_duplicate;
        Failure {
            first_set_at: first.filter(|_| failure.kind == Kind::Duplicate),
            ..failure
        }
    }

    #[must_use]
    pub fn has_begun(&self) -> bool {
        self.loading.spent().steps > 0
    }

    pub fn advance(mut self, steps: usize, said: &mut Vec<Said>) -> LoadingStep {
        let end = self.loading.spent().steps.saturating_add(steps);
        loop {
            let left = end.saturating_sub(self.loading.spent().steps);
            if left == 0 {
                return LoadingStep::GoesOn(Box::new(self));
            }
            match self.loading.advance(left) {
                Turn::Paused => return LoadingStep::GoesOn(Box::new(self)),
                Turn::Asked(mut call) => {
                    if self.is_of_the_default && call.name == "define-example" {
                        raise_each_side_to_a_point(&mut call);
                    }
                    let reply = self.reply_to(&call, said);
                    self.loading.reply(reply);
                }
                Turn::Ended(Err(failure)) => {
                    return LoadingStep::Failed(self.with_the_first_place(failure));
                }
                Turn::Ended(Ok(_)) => return self.end(),
            }
        }
    }

    fn end(self) -> LoadingStep {
        let start = self.loading.place_of(Span::default());
        if let Some(configuration) = self.loading.end() {
            LoadingStep::Loaded(Box::new(Layer {
                configuration,
                definitions: self.definitions,
            }))
        } else {
            let lost = "the loading gave no configuration, which is a fault of hanji";
            LoadingStep::Failed(Complaint::new(Kind::Internal, lost).failure(|_| start.clone()))
        }
    }

    fn reply_to(&mut self, call: &Call, said: &mut Vec<Said>) -> Reply {
        match call.name.as_str() {
            "claude-command" => return Reply::Value(list_of(&self.claude.start)),
            "claude-resume-command" => return Reply::Value(list_of(&self.claude.resume)),
            "log-message" => said.push(Said {
                text: text_said_in(call),
                place: self.loading.place_of(call.span),
            }),
            _ => {
                let taken = self
                    .definitions
                    .take(call, |span| self.loading.place_of(span));
                if let Err(complaint) = taken {
                    self.first_place_of_a_duplicate = complaint.place_of_the_first().cloned();
                    return Reply::Fails(complaint.into());
                }
            }
        }
        Reply::Value(Data::Boolean(true))
    }
}
