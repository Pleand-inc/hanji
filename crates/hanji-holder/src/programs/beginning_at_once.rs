use std::path::{Path, PathBuf};
use std::time::Instant;

use hanji_system::{Invocation, Person, PseudoTerminal};

use super::environment::{AGENT_SECRET, PROGRAM_OF_THE_HOLDER, Variables, with_what_hanji_gives};
use super::failure::Failure;
use super::named::folder_named;
use super::names_for_wsl::{ENTRIES_OF_AN_AGENT_TERMINAL, with_the_names_for_wsl};
use super::run::Run;
use super::secret;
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
    fn environment_of_a_terminal(&self, agent_secret: Option<&String>) -> Variables {
        let mut given = with_what_hanji_gives(self.settings.environment.clone());
        let Some(secret) = agent_secret else {
            return with_the_names_for_wsl(given, &[]);
        };
        given.insert(AGENT_SECRET.into(), secret.into());
        given.insert(
            PROGRAM_OF_THE_HOLDER.into(),
            self.settings.helper.clone().into(),
        );
        with_the_names_for_wsl(given, &ENTRIES_OF_AN_AGENT_TERMINAL)
    }

    pub(super) fn begin(&mut self, request: StartRequest, now: Instant) -> Result<Begun, Failure> {
        let mut pair = PseudoTerminal::open(request.room.into()).map_err(Failure::NoPair)?;
        let person = Person::of_the_user_database().map_err(Failure::NoPerson)?;
        let folder = folder_that_is_there(&request.folder, &person.home)?;
        let agent_secret = secret::of_an_agent_that_is(&request.wanted)?;
        let (program, arguments) = command_of(request.wanted, &person);
        let start = Invocation {
            program,
            arguments: arguments.into_iter().map(Into::into).collect(),
            environment: self.environment_of_a_terminal(agent_secret.as_ref()),
            folder: Some(folder),
        };
        let started = pair
            .start(&start, &self.settings.at_the_end_of_a_program)
            .map_err(Failure::NotStarted)?;
        let run = self.takes_in(Run {
            terminal: Some(request.terminal),
            is_a_command: agent_secret.is_some(),
            ..Run::that_starts((started, pair), None, now)
        });
        Ok(Begun {
            run,
            agent_secret,
            has_happened: self.runs_from_now_on(run),
        })
    }
}
