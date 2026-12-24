use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use hanji_lisp::{Content, Failure, Language, Reading, formatted};

use crate::configuration::folder::Folder;
use crate::configuration::output::{IT_DID_NOT_WORK, Output, failure_with_its_line};

const ONLY_LOOKS: &str = "--check";
const STANDARD_INPUT: &str = "-";
const NAME_OF_THE_STANDARD_INPUT: &str = "standard-input";
const ENDING: &str = "scm";
const ENDING_OF_A_NEW_FILE: &str = ".hanji-new";
const USAGE: &str = "hanji format [--check] [path ...], or hanji format [--check] -";

#[derive(Clone, PartialEq, Eq, Debug)]
struct Source {
    name: String,
    path: PathBuf,
}

fn text_of(name: &str, bytes: &[u8]) -> Result<String, Vec<Failure>> {
    if let Ok(text) = str::from_utf8(bytes) {
        return formatted(name, text).map_err(|failure| vec![*failure]);
    }
    let mut reading = Reading::starting_at(&Language::default(), name);
    reading.give(Content::Bytes(bytes.to_vec()));
    reading.end().map_or_else(Err, |_| Err(Vec::new()))
}

fn printed(failures: &[Failure], bytes: &[u8]) -> String {
    let failures = failures.iter();
    let lines: Vec<String> = failures
        .map(|failure| failure_with_its_line(failure, Some(bytes)))
        .collect();
    lines.join("\n")
}

fn sources_in(folder: &Folder) -> io::Result<Vec<Source>> {
    let mut sources = Vec::new();
    let mut seen = BTreeSet::new();
    let mut left = vec![folder.root.clone()];
    while let Some(inside) = left.pop() {
        if !seen.insert(inside.canonicalize()?) {
            continue;
        }
        for entry in fs::read_dir(inside)? {
            let path = entry?.path();
            if path.is_dir() {
                left.push(path);
            } else if path.extension().is_some_and(|ending| ending == ENDING) {
                let name = path.strip_prefix(&folder.root).unwrap_or(&path);
                sources.push(Source {
                    name: name.display().to_string(),
                    path,
                });
            }
        }
    }
    sources.sort_by(|one, other| one.name.cmp(&other.name));
    Ok(sources)
}

fn put_in_place((file, new): (&Path, &Path), text: &str) -> io::Result<()> {
    fs::copy(file, new)?;
    let mut written = File::create(new)?;
    written.write_all(text.as_bytes())?;
    written.sync_all()?;
    fs::rename(new, file)
}

fn replace_the_text_of(path: &Path, text: &str) -> io::Result<()> {
    let file = path.canonicalize()?;
    OpenOptions::new().write(true).open(&file)?;
    let mut new = file.clone().into_os_string();
    new.push(ENDING_OF_A_NEW_FILE);
    let new = PathBuf::from(new);
    put_in_place((&file, &new), text).or_else(|cause| {
        if new.exists() {
            fs::remove_file(&new)?;
        }
        Err(cause)
    })
}

fn format_one(source: &Source, (only_looks, output): (bool, &mut Output)) -> io::Result<()> {
    let bytes = fs::read(&source.path)?;
    match text_of(&source.name, &bytes) {
        Ok(text) if text.as_bytes() == bytes => {}
        Ok(_) if only_looks => {
            output.print(&source.name);
            output.status = IT_DID_NOT_WORK;
        }
        Ok(text) => replace_the_text_of(&source.path, &text)?,
        Err(failures) => {
            output.print(&printed(&failures, &bytes));
            output.status = IT_DID_NOT_WORK;
        }
    }
    Ok(())
}

fn format_the_input(only_looks: bool, input: &mut impl Read) -> Output {
    let mut output = Output::default();
    let mut bytes = Vec::new();
    if let Err(cause) = input.read_to_end(&mut bytes) {
        output.complain(&format!("hanji: the standard input was not read: {cause}"));
        output.status = IT_DID_NOT_WORK;
        return output;
    }
    match text_of(NAME_OF_THE_STANDARD_INPUT, &bytes) {
        Ok(text) if only_looks => {
            if text.as_bytes() != bytes {
                output.print(NAME_OF_THE_STANDARD_INPUT);
                output.status = IT_DID_NOT_WORK;
            }
        }
        Ok(text) => output.out = text.into_bytes(),
        Err(failures) => {
            output.complain(&printed(&failures, &bytes));
            output.status = IT_DID_NOT_WORK;
            if !only_looks {
                output.out = bytes;
            }
        }
    }
    output
}

#[must_use]
pub fn format(arguments: &[String], home: &Path, input: &mut impl Read) -> Output {
    let only_looks = arguments.iter().any(|argument| argument == ONLY_LOOKS);
    let others = arguments.iter().filter(|argument| *argument != ONLY_LOOKS);
    let paths: Vec<&String> = others.collect();
    if let [only] = paths.as_slice()
        && *only == STANDARD_INPUT
    {
        return format_the_input(only_looks, input);
    }
    if let Some(unknown) = paths.iter().find(|path| path.starts_with('-')) {
        return Output::called_wrongly(&format!("`{unknown}` is not known here; {USAGE}"));
    }
    let mut output = Output::default();
    let folder = Folder::of_the_user(home);
    let given = paths.iter().map(|path| Source {
        name: (*path).clone(),
        path: PathBuf::from(path),
    });
    let sources = if !paths.is_empty() {
        given.collect()
    } else if folder.root.is_dir() {
        match sources_in(&folder) {
            Ok(sources) => sources,
            Err(cause) => {
                output.complain(&format!("hanji: {}: {cause}", folder.root.display()));
                output.status = IT_DID_NOT_WORK;
                return output;
            }
        }
    } else {
        Vec::new()
    };
    for source in sources {
        if let Err(cause) = format_one(&source, (only_looks, &mut output)) {
            output.complain(&format!("hanji: {}: {cause}", source.name));
            output.status = IT_DID_NOT_WORK;
        }
    }
    output
}
