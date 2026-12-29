use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::Path;
use std::process::ExitCode;

use hanji_app::configuration::draw::draw;
use hanji_configuration::offers;
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_lisp::Language;
use serde::{Deserialize, Serialize};

const HOME_WITHOUT_A_CONFIGURATION: &str = "/no-such-home";
const COMMAND_OF_THE_MODULE_FOR_THE_WEB: &str = "claude";

#[derive(Deserialize)]
struct File {
    name: String,
    text: String,
}

#[derive(Deserialize)]
struct Asked {
    files: Vec<File>,
    calls: Vec<Vec<String>>,
}

#[derive(Serialize)]
struct Answered {
    out: String,
    errors: String,
    status: u8,
}

enum Failure {
    NotRead(serde_json::Error),
    NoLanguage(String),
    NotWritten(serde_json::Error),
}

impl Display for Failure {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(cause) => write!(out, "the files and the calls were not read: {cause}"),
            Self::NoLanguage(cause) => write!(out, "the language is wrong: {cause}"),
            Self::NotWritten(cause) => write!(out, "the answers were not written: {cause}"),
        }
    }
}

fn answered(asked: Asked, language: &Language) -> Vec<Answered> {
    let files = asked.files.into_iter();
    let shipped = Shipped {
        files: files
            .map(|File { name, text }| SourceFile { name, text })
            .collect(),
        claude: ClaudeCommands {
            start: vec![COMMAND_OF_THE_MODULE_FOR_THE_WEB.to_owned()],
            resume: vec![COMMAND_OF_THE_MODULE_FOR_THE_WEB.to_owned()],
        },
    };
    let home = Path::new(HOME_WITHOUT_A_CONFIGURATION);
    let calls = asked.calls.iter();
    calls
        .map(|call| {
            let output = draw(call, home, (language, &shipped));
            Answered {
                out: String::from_utf8_lossy(&output.out).into_owned(),
                errors: output.errors,
                status: output.status,
            }
        })
        .collect()
}

fn answer_what_is_asked() -> Result<(), Failure> {
    let asked: Asked = serde_json::from_reader(io::stdin()).map_err(Failure::NotRead)?;
    let language = offers::language().map_err(|cause| Failure::NoLanguage(cause.to_string()))?;
    serde_json::to_writer(io::stdout(), &answered(asked, &language)).map_err(Failure::NotWritten)
}

fn main() -> ExitCode {
    match answer_what_is_asked() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
