use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use conpty_oxide::blocking::Command;

use super::distribution::default_distribution;
use crate::{Failure, Invocation};

const PROGRAM_OF_WSL: &str = "wsl.exe";
const RUNS_WITHOUT_A_SHELL: &str = "--exec";
const SHELL_OF_EACH_DISTRIBUTION: &str = "/bin/sh";
const READS_A_SCRIPT: &str = "-c";
const BECOMES_THE_PROGRAM_IN_THE_SHELL_OF_THE_USER: &str =
    r#"exec "${SHELL:-/bin/sh}" -l -i -c 'exec "$0" "$@"' "$0" "$@""#;
const FOLDERS: &str = "PATH";
const ENDINGS: &str = "PATHEXT";
const USUAL_ENDINGS: &str = ".COM;.EXE;.BAT;.CMD";
const ENDINGS_OF_THE_COMMAND_INTERPRETER: [&str; 2] = ["bat", "cmd"];
const FOLDER_OF_WINDOWS: &str = "SystemRoot";
const USUAL_FOLDER_OF_WINDOWS: &str = r"C:\Windows";
const KEEPS_A_PERCENT_SIGN: &str = "%%cd:~,";

pub fn command_interpreter() -> PathBuf {
    env::var_os(FOLDER_OF_WINDOWS)
        .map_or_else(|| PathBuf::from(USUAL_FOLDER_OF_WINDOWS), PathBuf::from)
        .join(r"System32\cmd.exe")
}

fn value_of(name: &str, environment: &BTreeMap<OsString, OsString>) -> Option<OsString> {
    environment
        .iter()
        .find(|(other, _)| other.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

fn endings_in(list: &str) -> Vec<String> {
    list.split(';')
        .map(str::trim)
        .filter(|ending| ending.len() > 1 && ending.starts_with('.'))
        .map(str::to_owned)
        .collect()
}

pub fn endings_of_programs(given: Option<OsString>) -> Vec<String> {
    given
        .and_then(|list| list.into_string().ok())
        .map(|list| endings_in(&list))
        .filter(|endings| !endings.is_empty())
        .unwrap_or_else(|| endings_in(USUAL_ENDINGS))
}

pub fn ends_with_one_of(endings: &[String], path: &Path) -> bool {
    path.extension().is_some_and(|own| {
        endings
            .iter()
            .filter_map(|ending| ending.strip_prefix('.'))
            .any(|ending| own.eq_ignore_ascii_case(ending))
    })
}

fn with_an_ending(path: &Path, endings: &[String]) -> Option<PathBuf> {
    let as_it_is = Some(path.to_owned()).filter(|path| ends_with_one_of(endings, path));
    let with_each = endings.iter().map(|ending| {
        let mut name = path.as_os_str().to_owned();
        name.push(ending);
        PathBuf::from(name)
    });
    as_it_is
        .into_iter()
        .chain(with_each)
        .find(|path| path.is_file())
}

fn is_named_with_a_folder(program: &Path) -> bool {
    program.components().count() > 1 || program.is_absolute()
}

fn folders_that_may_hold(start: &Invocation) -> Vec<PathBuf> {
    if is_named_with_a_folder(&start.program) {
        return vec![start.folder.clone().unwrap_or_default()];
    }
    value_of(FOLDERS, &start.environment).map_or_default(|folders| {
        env::split_paths(&folders)
            .filter(|folder| folder.is_absolute())
            .collect()
    })
}

fn program_of(start: &Invocation) -> io::Result<PathBuf> {
    let endings = endings_of_programs(value_of(ENDINGS, &start.environment));
    folders_that_may_hold(start)
        .iter()
        .find_map(|folder| with_an_ending(&folder.join(&start.program), &endings))
        .ok_or_else(|| {
            let text = format!("no program {} was found", start.program.display());
            io::Error::new(ErrorKind::NotFound, text)
        })
}

fn text_of(argument: &OsStr) -> io::Result<&str> {
    argument
        .to_str()
        .filter(|text| !text.contains(['\0', '\r', '\n']))
        .ok_or_else(|| {
            let text = "a file of the command interpreter takes no such argument";
            io::Error::new(ErrorKind::InvalidInput, text)
        })
}

fn quoted(argument: &str) -> String {
    let mut quoted = String::from('"');
    let mut backslashes = 0;
    for character in argument.chars() {
        match character {
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes));
                quoted.push('"');
            }
            '%' => quoted.push_str(KEEPS_A_PERCENT_SIGN),
            _ => {}
        }
        backslashes = if character == '\\' {
            backslashes + 1
        } else {
            0
        };
        quoted.push(character);
    }
    quoted.push_str(&"\\".repeat(backslashes));
    quoted.push('"');
    quoted
}

fn line_for_the_command_interpreter(file: &Path, start: &Invocation) -> io::Result<String> {
    let mut words = vec![format!("\"{}\"", text_of(file.as_os_str())?)];
    for argument in &start.arguments {
        words.push(quoted(text_of(argument)?));
    }
    Ok(format!("/e:ON /v:OFF /d /s /c \"{}\"", words.join(" ")))
}

fn runs_in_the_command_interpreter(program: &Path) -> bool {
    program.extension().is_some_and(|ending| {
        ENDINGS_OF_THE_COMMAND_INTERPRETER
            .iter()
            .any(|other| ending.eq_ignore_ascii_case(other))
    })
}

fn is_a_name(name: &OsStr) -> bool {
    !name.is_empty() && !name.as_encoded_bytes().contains(&b'=')
}

fn first_wsl_of(start: &Invocation) -> Option<PathBuf> {
    if is_named_with_a_folder(&start.program) {
        return None;
    }
    folders_that_may_hold(start)
        .iter()
        .map(|folder| folder.join(PROGRAM_OF_WSL))
        .find(|file| file.is_file())
}

fn through(wsl: PathBuf, start: &Invocation) -> Invocation {
    let of_wsl = [
        RUNS_WITHOUT_A_SHELL,
        SHELL_OF_EACH_DISTRIBUTION,
        READS_A_SCRIPT,
        BECOMES_THE_PROGRAM_IN_THE_SHELL_OF_THE_USER,
    ];
    let of_wsl = of_wsl.map(OsString::from).into_iter();
    let program = start.program.clone().into_os_string();
    Invocation {
        program: wsl,
        arguments: of_wsl
            .chain([program])
            .chain(start.arguments.iter().cloned())
            .collect(),
        ..start.clone()
    }
}

fn start_in_wsl(
    start: &Invocation,
    distribution: impl FnOnce() -> Option<String>,
) -> Option<Invocation> {
    let wsl = first_wsl_of(start)?;
    distribution().map(|_| through(wsl, start))
}

pub fn command_of(start: &Invocation) -> Result<Command, Failure> {
    match program_of(start) {
        Ok(program) => command_for(&program, start),
        Err(not_found) => {
            let in_wsl = start_in_wsl(start, default_distribution).ok_or(not_found)?;
            command_for(&in_wsl.program, &in_wsl)
        }
    }
}

fn command_for(program: &Path, start: &Invocation) -> Result<Command, Failure> {
    let mut command = if runs_in_the_command_interpreter(program) {
        let mut command = Command::new(command_interpreter());
        command.raw_arg(line_for_the_command_interpreter(program, start)?);
        command
    } else {
        let mut command = Command::new(program);
        command.args(&start.arguments);
        command
    };
    command
        .env_clear()
        .envs(start.environment.iter().filter(|(name, _)| is_a_name(name)));
    if let Some(folder) = &start.folder {
        command.current_dir(folder);
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process;
    use std::slice;

    use super::*;

    const COMMAND: [&str; 3] = ["--resume", "two words", ""];

    struct Folders(PathBuf);

    impl Folders {
        fn for_the_test(name: &str) -> Self {
            let path = env::temp_dir().join(format!("hanji-{}-{name}", process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn with_wsl(&self, name: &str) -> PathBuf {
            let folder = self.0.join(name);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join(PROGRAM_OF_WSL), "").unwrap();
            folder
        }
    }

    impl Drop for Folders {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap_or_default();
        }
    }

    fn start_of(program: &str, folders: &[PathBuf]) -> Invocation {
        let path = env::join_paths(folders).unwrap();
        Invocation {
            program: program.into(),
            arguments: COMMAND.map(OsString::from).into(),
            environment: BTreeMap::from([("Path".into(), path)]),
            folder: Some(r"C:\Windows".into()),
        }
    }

    #[test]
    fn a_name_that_windows_lacks_starts_the_first_wsl_of_the_path_with_the_command_as_arguments() {
        let folders = Folders::for_the_test("first-wsl");
        let (first, second) = (folders.with_wsl("first"), folders.with_wsl("second"));
        let start = start_of("claude", &[first.clone(), second]);
        let in_wsl = start_in_wsl(&start, || Some("Ubuntu".to_owned())).unwrap();
        let words = [
            "--exec",
            "/bin/sh",
            "-c",
            r#"exec "${SHELL:-/bin/sh}" -l -i -c 'exec "$0" "$@"' "$0" "$@""#,
            "claude",
            "--resume",
            "two words",
            "",
        ];
        let expected = Invocation {
            program: first.join("wsl.exe"),
            arguments: words.map(OsString::from).into(),
            ..start.clone()
        };
        assert_eq!(in_wsl, expected);
    }

    #[test]
    fn a_user_without_a_distribution_starts_nothing_in_wsl() {
        let folders = Folders::for_the_test("no-distribution");
        let start = start_of("claude", &[folders.with_wsl("only")]);
        assert_eq!(start_in_wsl(&start, || None), None);
    }

    #[test]
    fn a_path_without_wsl_starts_nothing_in_wsl() {
        let folders = Folders::for_the_test("no-wsl");
        let start = start_of("claude", slice::from_ref(&folders.0));
        assert_eq!(start_in_wsl(&start, || Some("Ubuntu".to_owned())), None);
    }

    #[test]
    fn a_program_that_is_named_with_a_folder_is_not_started_in_wsl() {
        let folders = Folders::for_the_test("with-a-folder");
        let start = start_of(r"tools\nowhere-at-all", &[folders.with_wsl("only")]);
        assert_eq!(start_in_wsl(&start, || Some("Ubuntu".to_owned())), None);
    }
}
