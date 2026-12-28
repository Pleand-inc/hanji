use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_system::{Invocation, Person, PseudoTerminal};

use super::environment::with_what_hanji_gives;
use super::failure::Failure;
use super::named::folder_named;
use super::names_for_wsl::with_the_names_for_wsl;
use super::run::Run;
use super::table::{Begun, Programs};
use super::wanted::{Command, StartRequest, Wanted};

fn folder_that_is_there(name: &str, home: &Path) -> Result<PathBuf, Failure> {
    folder_named(name, home)
        .filter(|folder| folder.is_dir())
        .ok_or(Failure::FolderMissing)
}

fn command_of(wanted: Wanted, person: &Person) -> (PathBuf, Vec<String>) {
    match wanted {
        Wanted::Agent(Command { program, arguments }) => (
            folder_named(&program, &person.home).unwrap_or_else(|| program.into()),
            arguments,
        ),
        Wanted::DrawerShell => (person.shell.clone(), Vec::new()),
    }
}

impl Programs {
    pub(super) fn begin(&mut self, request: StartRequest, now: Instant) -> Result<Begun, Failure> {
        let mut pair = PseudoTerminal::open(request.room.into()).map_err(Failure::NoPair)?;
        let person = Person::of_the_user_database().map_err(Failure::NoPerson)?;
        let folder = folder_that_is_there(&request.folder, &person.home)?;
        let is_a_command = matches!(request.wanted, Wanted::Agent(_));
        let (program, arguments) = command_of(request.wanted, &person);
        let start = Invocation {
            program,
            arguments: arguments.into_iter().map(Into::into).collect(),
            environment: with_the_names_for_wsl(with_what_hanji_gives(
                self.settings.environment.clone(),
            )),
            folder: Some(folder),
        };
        let program = pair
            .start(&start, &self.settings.at_the_end_of_a_program)
            .map_err(Failure::NotStarted)?;
        let run = self.takes_in(Run {
            terminal: Some(request.terminal),
            is_a_command,
            ..Run::that_starts((program, pair), None, now)
        });
        Ok(Begun {
            run,
            agent_secret: None,
            has_happened: self.runs_from_now_on(run),
        })
    }
}
