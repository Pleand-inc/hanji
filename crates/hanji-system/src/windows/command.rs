use std::collections::BTreeMap;
use std::env;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use conpty_oxide::blocking::Command;

use super::distribution::default_distribution;
use super::words_of_wsl::distribution_chosen_by;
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

#[derive(PartialEq, Eq, Debug)]
struct Found {
    start: Invocation,
    distribution: Option<String>,
}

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

fn line_for_the_command_interpreter(start: &Invocation) -> io::Result<String> {
    let mut words = vec![format!("\"{}\"", text_of(start.program.as_os_str())?)];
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

fn start_in_wsl(start: &Invocation, default_one: impl FnOnce() -> Option<String>) -> Option<Found> {
    let wsl = first_wsl_of(start)?;
    default_one().map(|name| Found {
        start: through(wsl, start),
        distribution: Some(name),
    })
}

fn distribution_of(
    start: &Invocation,
    default_one: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let name = start.program.file_name()?;
    if !name.eq_ignore_ascii_case(PROGRAM_OF_WSL) {
        return None;
    }
    let words = start.arguments.iter().map(|word| word.to_str());
    distribution_chosen_by(&words.collect::<Option<Vec<_>>>()?, default_one)
}

fn found_for(
    start: &Invocation,
    default_one: impl FnOnce() -> Option<String>,
) -> io::Result<Found> {
    match program_of(start) {
        Ok(program) => {
            let start = Invocation {
                program,
                ..start.clone()
            };
            Ok(Found {
                distribution: distribution_of(&start, default_one),
                start,
            })
        }
        Err(not_found) => start_in_wsl(start, default_one).ok_or(not_found),
    }
}

pub fn command_of(start: &Invocation) -> Result<(Command, Option<String>), Failure> {
    let Found {
        start,
        distribution,
    } = found_for(start, default_distribution)?;
    Ok((command_for(&start)?, distribution))
}

fn command_for(start: &Invocation) -> Result<Command, Failure> {
    let mut command = if runs_in_the_command_interpreter(&start.program) {
        let mut command = Command::new(command_interpreter());
        command.raw_arg(line_for_the_command_interpreter(start)?);
        command
    } else {
        let mut command = Command::new(&start.program);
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
    const DEFAULT_ONE: &str = "play";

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
        let in_wsl = found_for(&start, || Some("Ubuntu".to_owned())).unwrap();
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
        let expected = Found {
            start: Invocation {
                program: first.join("wsl.exe"),
                arguments: words.map(OsString::from).into(),
                ..start.clone()
            },
            distribution: Some("Ubuntu".to_owned()),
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

    fn found_beside_a_default_distribution(start: &Invocation) -> Found {
        found_for(start, || Some(DEFAULT_ONE.to_owned())).unwrap()
    }

    fn distribution_of_wsl_with(folders: &Folders, words: &[&str]) -> Option<String> {
        let start = Invocation {
            arguments: words.iter().map(OsString::from).collect(),
            ..start_of("wsl", &[folders.with_wsl("only")])
        };
        found_beside_a_default_distribution(&start).distribution
    }

    #[test]
    fn wsl_has_the_distribution_that_its_words_name_however_the_command_names_wsl() {
        let folders = Folders::for_the_test("names-of-wsl");
        let folder = folders.with_wsl("only");
        let with_its_folder = folder.join("WSL.EXE");
        for program in ["wsl", "wsl.exe", with_its_folder.to_str().unwrap()] {
            let start = Invocation {
                arguments: vec!["-d".into(), "dev".into()],
                ..start_of(program, slice::from_ref(&folder))
            };
            let found = found_beside_a_default_distribution(&start);
            assert_eq!(found.distribution.as_deref(), Some("dev"), "{program}");
            assert_eq!(found.start.arguments, start.arguments);
        }
    }

    #[test]
    fn a_distribution_is_named_after_each_option_that_takes_a_value() {
        let folders = Folders::for_the_test("values-of-options");
        for words in [
            ["--distribution", "dev"].as_slice(),
            &["~", "-u", "person", "--cd", "/tmp", "-d", "dev"],
            &["--user", "-d", "-d", "dev"],
            &["--shell-type", "login", "-d", "dev"],
            &["--parent-console", "7", "-d", "dev"],
            &["--not-known", "-d", "dev"],
            &["-d", "dev", "--", "tool", "-d", "other"],
        ] {
            let told = distribution_of_wsl_with(&folders, words);
            assert_eq!(told.as_deref(), Some("dev"), "{words:?}");
        }
    }

    #[test]
    fn a_word_of_the_command_for_the_distribution_names_none_and_the_default_one_stays() {
        let folders = Folders::for_the_test("words-of-the-command");
        for words in [
            [].as_slice(),
            &["--", "tool", "-d", "dev"],
            &["-e", "tool", "-d", "dev"],
            &["--exec", "tool", "-d", "dev"],
            &["tool", "-d", "dev"],
            &["--", "tool", "--system"],
            &["--", "0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11"],
            &["0c1f8a52-6f0e-4a39-9a55"],
            &["0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a1g"],
        ] {
            let told = distribution_of_wsl_with(&folders, words);
            assert_eq!(told.as_deref(), Some(DEFAULT_ONE), "{words:?}");
        }
    }

    #[test]
    fn a_distribution_that_is_chosen_by_another_thing_than_its_name_gives_no_name() {
        let folders = Folders::for_the_test("chosen-without-a-name");
        for words in [
            ["{0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11}", "tool"].as_slice(),
            &["0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11", "tool"],
            &["0C1F8A52-6F0E-4A39-9A55-3D1F3F0F7A11", "-d", "dev"],
            &[
                "--distribution-id",
                "{0c1f8a52-6f0e-4a39-9a55-3d1f3f0f7a11}",
            ],
            &["--system"],
            &["-d", "dev", "--system"],
        ] {
            let told = distribution_of_wsl_with(&folders, words);
            assert_eq!(told, None, "{words:?}");
        }
    }

    #[test]
    fn wsl_of_a_user_without_a_default_distribution_has_none() {
        let folders = Folders::for_the_test("wsl-without-a-default");
        let start = Invocation {
            arguments: Vec::new(),
            ..start_of("wsl.exe", &[folders.with_wsl("only")])
        };
        let found = found_for(&start, || None).unwrap();
        assert_eq!(found.distribution, None);
    }

    #[test]
    fn another_program_of_windows_has_no_distribution() {
        let folders = Folders::for_the_test("other-programs");
        let folder = folders.with_wsl("only");
        fs::write(folder.join("tool.exe"), "").unwrap();
        fs::write(folder.join("into-wsl.cmd"), "@wsl.exe\r\n").unwrap();
        for program in ["tool", "into-wsl"] {
            let start = start_of(program, slice::from_ref(&folder));
            let found = found_beside_a_default_distribution(&start);
            assert_eq!(found.distribution, None, "{program}");
        }
    }
}
