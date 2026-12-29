use std::fs;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use hanji_configuration::lines::writing::lines_of_the_default;
use hanji_configuration::loaded::fault_with_its_line;
use hanji_configuration::output::{IT_DID_NOT_WORK, Output};
use hanji_configuration::reference::names;
use hanji_configuration::shipped::Shipped;
use hanji_lisp::Language;

use crate::configuration::check::check;
use crate::configuration::draw::draw;
use crate::configuration::format::format;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Check,
    Draw,
    Names,
    Lines,
    Format,
    WriteDefault,
}

impl Tool {
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        match word {
            "check" => Some(Self::Check),
            "draw" => Some(Self::Draw),
            "names" => Some(Self::Names),
            "lines" => Some(Self::Lines),
            "format" => Some(Self::Format),
            "write-default" => Some(Self::WriteDefault),
            _ => None,
        }
    }

    pub fn run(
        self,
        (arguments, input): (&[String], &mut impl Read),
        (home, language, shipped): (&Path, &Language, &Shipped),
    ) -> Output {
        match self {
            Self::Check => check(arguments, home, (language, shipped)),
            Self::Draw => draw(arguments, home, (language, shipped)),
            Self::Names => names(arguments, language),
            Self::Lines => lines(arguments, (language, shipped)),
            Self::Format => format(arguments, home, input),
            Self::WriteDefault => write_default(arguments, shipped),
        }
    }
}

fn lines(arguments: &[String], known: (&Language, &Shipped)) -> Output {
    if let Some(unknown) = arguments.first() {
        return Output::called_wrongly(&format!("`{unknown}` is not known; hanji lines"));
    }
    let mut output = Output::default();
    match lines_of_the_default(known) {
        Ok(lines) => {
            for line in lines {
                output.print(&line);
            }
        }
        Err(faults) => {
            for fault in faults {
                output.complain(&fault_with_its_line(&fault, (&[], known.1)));
            }
            output.status = IT_DID_NOT_WORK;
        }
    }
    output
}

fn is_empty_or_missing(folder: &Path) -> io::Result<bool> {
    match fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().is_none()),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(true),
        Err(cause) => Err(cause),
    }
}

fn write_the_files(folder: &Path, shipped: &Shipped) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for file in &shipped.files {
        let path = folder.join(&file.name);
        if let Some(inside) = path.parent() {
            fs::create_dir_all(inside)?;
        }
        fs::write(path, &file.text)?;
    }
    Ok(())
}

fn write_default(arguments: &[String], shipped: &Shipped) -> Output {
    let [folder] = arguments else {
        return Output::called_wrongly("one folder is needed; hanji write-default <folder>");
    };
    let folder = Path::new(folder);
    let written = match is_empty_or_missing(folder) {
        Ok(true) => write_the_files(folder, shipped).map_err(|cause| cause.to_string()),
        Ok(false) => Err("the folder is not empty".to_owned()),
        Err(cause) => Err(cause.to_string()),
    };
    let mut output = Output::default();
    match written {
        Ok(()) => {
            for file in &shipped.files {
                output.print(&folder.join(&file.name).display().to_string());
            }
        }
        Err(cause) => {
            output.complain(&format!("hanji: {}: {cause}", folder.display()));
            output.status = IT_DID_NOT_WORK;
        }
    }
    output
}
