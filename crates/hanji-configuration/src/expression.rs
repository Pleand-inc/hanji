use hanji_lisp::{
    Caller, Content, Failure, Function, Group, Kind, Language, Place, ReadForm, Reading, Span,
    read_forms,
};

use crate::command_palette::AnswerInThePalette;
use crate::layers::Layer;
use crate::loading::{FILE_OF_THE_SETTINGS, FIRST_FILE, LoadingLayer, LoadingStep};
use crate::request::Notice;
use crate::sentences;
use crate::shipped::ClaudeCommands;

pub const FILE_OF_AN_EXPRESSION: &str = "/expression";
const COMMAND: &str = "expression";
const DEFINITION: &str = "define";
const LINES_BEFORE_THE_TEXT: u32 = 1;

pub type FilesInForce = [(String, Vec<u8>)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ExpressionNumber(pub u64);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Expression {
    pub number: ExpressionNumber,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct EndedExpression {
    pub number: ExpressionNumber,
    pub answer: AnswerInThePalette,
    pub notice_elsewhere: Option<Notice>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum NotRun {
    SeveralForms(Box<Failure>),
    OnlyInAFile(Box<Failure>),
    Failed(Box<Failure>),
}

#[derive(Debug)]
pub struct ExpressionBeingRead {
    pub expression: Expression,
    form: ReadForm,
    command: String,
    loading: Box<LoadingLayer>,
}

#[derive(Debug)]
pub struct ReadExpression {
    pub expression: Expression,
    pub form: ReadForm,
    pub layer: Layer,
    pub function: Function,
}

#[derive(Debug)]
pub enum StepOfReading {
    GoesOn(Box<ExpressionBeingRead>),
    Read(Box<ReadExpression>),
    Ended(Expression, NotRun),
}

fn place_as_told(place: Place) -> Place {
    if place.file != FILE_OF_AN_EXPRESSION {
        return place;
    }
    Place {
        line: place.line.saturating_sub(LINES_BEFORE_THE_TEXT),
        end_line: place.end_line.saturating_sub(LINES_BEFORE_THE_TEXT),
        ..place
    }
}

fn as_told(failure: Failure) -> Failure {
    let calls = failure.calls.into_iter().map(|caller| Caller {
        place: place_as_told(caller.place),
        ..caller
    });
    Failure {
        place: place_as_told(failure.place),
        calls: calls.collect(),
        ..failure
    }
}

fn head_of(form: &ReadForm) -> Option<&str> {
    form.forms().first().and_then(ReadForm::symbol)
}

fn is_a_call_for_files_at(form: &ReadForm, place: &Place, of_files: &[&str]) -> bool {
    let is_there = (form.place.line, form.place.column) == (place.line, place.column);
    let is_of_files = head_of(form).is_some_and(|head| of_files.contains(&head));
    is_there && is_of_files
        || form
            .forms()
            .iter()
            .any(|inside| is_a_call_for_files_at(inside, place, of_files))
}

fn failure_at(place: Place, kind: Kind, message: &str) -> Failure {
    Failure {
        kind,
        place,
        first_set_at: None,
        message: message.to_owned(),
        expected: String::new(),
        found: String::new(),
        nearest: None,
        calls: Vec::new(),
    }
}

fn nothing_to_run() -> Failure {
    let start = Place {
        file: FILE_OF_AN_EXPRESSION.to_owned(),
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 1,
    };
    failure_at(start, Kind::Read, "the text holds no form")
}

fn the_form_in(text: &str) -> Result<ReadForm, NotRun> {
    let forms = read_forms(FILE_OF_AN_EXPRESSION, text).map_err(|failures| {
        let first = failures.into_iter().next();
        NotRun::Failed(Box::new(first.unwrap_or_else(nothing_to_run)))
    })?;
    let mut forms = forms.into_iter();
    let first = forms
        .next()
        .ok_or_else(|| NotRun::Failed(Box::new(nothing_to_run())))?;
    if let Some(second) = forms.next() {
        let message = "one expression runs at a time";
        let failure = failure_at(second.place, Kind::Read, message);
        return Err(NotRun::SeveralForms(Box::new(failure)));
    }
    Ok(first)
}

fn name_that_no_command_has(files: &FilesInForce) -> String {
    let mut name = COMMAND.to_owned();
    while files
        .iter()
        .any(|(_, bytes)| String::from_utf8_lossy(bytes).contains(&name))
    {
        name.push('-');
    }
    name
}

fn reading_after(files: &FilesInForce, language: &Language) -> Reading {
    let is_there = |name: &&str| files.iter().any(|(held, _)| held == name);
    let mut names = [FIRST_FILE, FILE_OF_THE_SETTINGS]
        .into_iter()
        .filter(is_there)
        .chain([FILE_OF_AN_EXPRESSION]);
    let first = names.next().unwrap_or(FILE_OF_AN_EXPRESSION);
    let first = Reading::starting_at(language, first);
    names.fold(first, Reading::ending_with)
}

fn content_of(files: &FilesInForce, name: &str) -> Content {
    let held = files.iter().find(|(held, _)| held == name);
    held.map_or(Content::Missing, |(_, bytes)| Content::Bytes(bytes.clone()))
}

impl NotRun {
    #[must_use]
    pub fn of(failure: Failure, (form, language): (&ReadForm, &Language)) -> Self {
        let failure = Box::new(as_told(failure));
        let names = language.names().iter();
        let of_files: Vec<&str> = names
            .filter(|described| described.allowed == Group::Loading)
            .map(|described| described.name.as_str())
            .chain([DEFINITION])
            .collect();
        let is_only_for_files = failure.kind == Kind::NotAllowedHere
            && failure.place.file == FILE_OF_AN_EXPRESSION
            && is_a_call_for_files_at(form, &failure.place, &of_files);
        if is_only_for_files {
            Self::OnlyInAFile(failure)
        } else {
            Self::Failed(failure)
        }
    }

    #[must_use]
    pub fn failure(&self) -> &Failure {
        match self {
            Self::SeveralForms(failure) | Self::OnlyInAFile(failure) | Self::Failed(failure) => {
                failure
            }
        }
    }

    #[must_use]
    pub fn answer(&self) -> AnswerInThePalette {
        let sentence = match self {
            Self::SeveralForms(_) => sentences::ONE_EXPRESSION_AT_A_TIME.to_owned(),
            Self::OnlyInAFile(failure) => {
                let place = sentences::place_in_words(&failure.place);
                format!("{place}: {}", sentences::ONLY_IN_A_FILE)
            }
            Self::Failed(failure) => {
                let place = sentences::place_in_words(&failure.place);
                format!("{place}: {}", sentences::on_what_is_wrong(failure))
            }
        };
        AnswerInThePalette {
            sentence: Some(sentence),
            lines: self.lines_under_the_sentence(),
        }
    }

    fn lines_under_the_sentence(&self) -> Vec<String> {
        match self {
            Self::SeveralForms(_) | Self::OnlyInAFile(_) => Vec::new(),
            Self::Failed(failure) => {
                if let Some(nearest) = &failure.nearest {
                    return vec![sentences::of_the_nearest(nearest)];
                }
                let told = [("expected", &failure.expected), ("found", &failure.found)];
                let told = told.into_iter().filter(|(_, text)| !text.is_empty());
                [failure.message.clone()]
                    .into_iter()
                    .chain(told.map(|(word, text)| format!("{word} {text}")))
                    .collect()
            }
        }
    }
}

impl ReadExpression {
    #[must_use]
    pub fn place_of(&self, span: Span) -> Place {
        place_as_told(self.layer.configuration.place_of(span))
    }
}

impl ExpressionBeingRead {
    #[must_use]
    pub fn has_begun(&self) -> bool {
        self.loading.has_begun()
    }

    pub fn of(
        expression: Expression,
        files: &FilesInForce,
        (language, claude): (&Language, &ClaudeCommands),
    ) -> StepOfReading {
        let form = match the_form_in(&expression.text) {
            Ok(form) => form,
            Err(not_run) => return StepOfReading::Ended(expression, not_run),
        };
        let command = name_that_no_command_has(files);
        let text = format!(
            "(define-command '{command} (lambda () (and\n{}\n)))",
            expression.text
        );
        let mut reading = reading_after(files, language);
        while let Some(name) = reading.wanted().map(str::to_owned) {
            let content = if name == FILE_OF_AN_EXPRESSION {
                Content::Bytes(text.clone().into_bytes())
            } else {
                content_of(files, &name)
            };
            reading.give(content);
        }
        match reading.end() {
            Ok(loading) => StepOfReading::GoesOn(Box::new(Self {
                expression,
                form,
                command,
                loading: Box::new(LoadingLayer::of(Box::new(loading), claude.clone())),
            })),
            Err(failures) => {
                let failure = failures.into_iter().next().unwrap_or_else(nothing_to_run);
                let not_run = NotRun::of(failure, (&form, language));
                StepOfReading::Ended(expression, not_run)
            }
        }
    }

    #[must_use]
    pub fn advance(self, steps: usize, language: &Language) -> StepOfReading {
        let Self {
            expression,
            form,
            command,
            loading,
        } = self;
        match loading.advance(steps, &mut Vec::new()) {
            LoadingStep::GoesOn(loading) => StepOfReading::GoesOn(Box::new(Self {
                expression,
                form,
                command,
                loading,
            })),
            LoadingStep::Failed(failure) => {
                let not_run = NotRun::of(failure, (&form, language));
                StepOfReading::Ended(expression, not_run)
            }
            LoadingStep::Loaded(layer) => {
                let Some(defined) = layer.definitions.command(&command) else {
                    let not_run = NotRun::Failed(Box::new(nothing_to_run()));
                    return StepOfReading::Ended(expression, not_run);
                };
                StepOfReading::Read(Box::new(ReadExpression {
                    expression,
                    form,
                    layer: *layer,
                    function: defined.function,
                }))
            }
        }
    }
}
