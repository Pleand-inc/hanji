use hanji_lisp::{Failure, Place};
use serde::Serialize;

pub const IT_WORKED: u8 = 0;
pub const IT_DID_NOT_WORK: u8 = 1;
pub const CALLED_WRONGLY: u8 = 2;
pub const VERSION_OF_THE_JSON: u32 = 1;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Output {
    pub out: Vec<u8>,
    pub errors: String,
    pub status: u8,
}

impl Output {
    #[must_use]
    pub fn called_wrongly(text: &str) -> Self {
        Self {
            errors: format!("hanji: {text}\n"),
            status: CALLED_WRONGLY,
            ..Self::default()
        }
    }

    pub fn print(&mut self, text: &str) {
        self.out.extend_from_slice(text.as_bytes());
        self.out.push(b'\n');
    }

    pub fn complain(&mut self, text: &str) {
        self.errors.push_str(text);
        self.errors.push('\n');
    }

    pub fn print_as_json(&mut self, value: &impl Serialize) {
        match serde_json::to_string_pretty(value) {
            Ok(text) => self.print(&text),
            Err(cause) => {
                self.complain(&format!("hanji: the JSON was not written: {cause}"));
                self.status = IT_DID_NOT_WORK;
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintedPlace {
    file: String,
    line: u32,
    column: u32,
    end_line: u32,
    end_column: u32,
}

impl From<&Place> for PrintedPlace {
    fn from(place: &Place) -> Self {
        Self {
            file: place.file.clone(),
            line: place.line,
            column: place.column,
            end_line: place.end_line,
            end_column: place.end_column,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct PrintedCall {
    name: String,
    #[serde(flatten)]
    place: PrintedPlace,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
pub struct PrintedFailure {
    kind: &'static str,
    #[serde(flatten)]
    place: PrintedPlace,
    message: String,
    expected: String,
    found: String,
    calls: Vec<PrintedCall>,
}

impl From<&Failure> for PrintedFailure {
    fn from(failure: &Failure) -> Self {
        let calls = failure.calls.iter().map(|caller| PrintedCall {
            name: caller.name.clone(),
            place: PrintedPlace::from(&caller.place),
        });
        Self {
            kind: failure.kind.name(),
            place: PrintedPlace::from(&failure.place),
            message: failure.message.clone(),
            expected: failure.expected.clone(),
            found: failure.found.clone(),
            calls: calls.collect(),
        }
    }
}

#[must_use]
pub fn failure_with_its_line(failure: &Failure, source: Option<&[u8]>) -> String {
    let Failure {
        kind,
        place,
        message,
        expected,
        found,
        calls,
        ..
    } = failure;
    let mut lines = vec![format!("{place}: {kind}: {message}")];
    let text = String::from_utf8_lossy(source.unwrap_or_default());
    let number = usize::try_from(place.line).unwrap_or(usize::MAX);
    if let Some(line) = text.lines().nth(number.saturating_sub(1)) {
        lines.push(format!("  {line}"));
    }
    if !expected.is_empty() {
        lines.push(format!("  expected {expected}"));
    }
    if !found.is_empty() {
        lines.push(format!("  found {found}"));
    }
    let calls = calls.iter();
    lines.extend(calls.map(|caller| format!("  in {} at {}", caller.name, caller.place)));
    lines.join("\n")
}
