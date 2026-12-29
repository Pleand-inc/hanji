use std::convert::Infallible;
use std::env;
use std::ffi::OsStr;
use std::fmt;
use std::io;
use std::path::Path;
use std::process;

use hanji_system::Person;
use hanji_system::files::may_be_run;
use hanji_system::helper::{
    CaughtSignals, become_the_program, close_what_this_program_did_not_open, login_shell,
    take_the_terminal_at_the_standard_input,
};
use serde::de::DeserializeOwned;

use super::environment::{AGENT_SECRET, PROGRAM_OF_THE_HOLDER, Variables};
use super::environment_of_a_login::{FOLDER, of_a_program};
use super::failure::Reason;
use super::named::folder_named;
use super::order::{CommandOrder, ORDER, PROGRAM_OF_THE_HELPER, ShellOrder, WayBack};
use super::report::{Outcome, Report};
use super::search::Places;
use super::wanted::{Command, Wanted};

const LINE_OF_THE_SHELL: &str = r#"exec "$HANJI_START_PROGRAM" start-command"#;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Shell,
    Command,
}

impl Step {
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        [Self::Shell, Self::Command]
            .into_iter()
            .find(|step| step.word() == word)
    }

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Shell => "start",
            Self::Command => "start-command",
        }
    }
}

#[derive(Debug)]
pub enum Failure {
    NoOrder,
    OrderNotRead(serde_json::Error),
    OrderNotWritten(serde_json::Error),
    NoTerminal(hanji_system::Failure),
    NoLimit(hanji_system::Failure),
    NoPerson(hanji_system::Failure),
    NoSuchFolder,
    FolderNotEntered(io::Error),
    NoSuchShell,
    NoSuchCommand,
    DescriptorsNotClosed(hanji_system::Failure),
    SignalsNotReset(hanji_system::Failure),
    NotTold(io::Error),
    NotRun(hanji_system::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoOrder => formatter.write_str("no order was given"),
            Self::OrderNotRead(cause) => write!(formatter, "the order was not read: {cause}"),
            Self::OrderNotWritten(cause) => write!(formatter, "no order was written: {cause}"),
            Self::NoTerminal(cause) => write!(formatter, "the terminal was not taken: {cause}"),
            Self::NoLimit(cause) => write!(formatter, "the limit was not set: {cause}"),
            Self::NoPerson(cause) => write!(formatter, "the user was not found: {cause}"),
            Self::NoSuchFolder => formatter.write_str("the folder is of another kind"),
            Self::FolderNotEntered(cause) => {
                write!(formatter, "the folder was not entered: {cause}")
            }
            Self::NoSuchShell => formatter.write_str("the shell cannot be run"),
            Self::NoSuchCommand => formatter.write_str("the command was not found"),
            Self::DescriptorsNotClosed(cause) => {
                write!(formatter, "a descriptor was not closed: {cause}")
            }
            Self::SignalsNotReset(cause) => write!(formatter, "a signal was not reset: {cause}"),
            Self::NotTold(cause) => write!(formatter, "the holder was not told: {cause}"),
            Self::NotRun(cause) => write!(formatter, "the program was not run: {cause}"),
        }
    }
}

impl Failure {
    fn reason(&self) -> Reason {
        match self {
            Self::NoSuchFolder | Self::FolderNotEntered(_) => Reason::FolderMissing,
            Self::NoSuchCommand => Reason::CommandMissing,
            Self::NoOrder
            | Self::OrderNotRead(_)
            | Self::OrderNotWritten(_)
            | Self::NoTerminal(_)
            | Self::NoLimit(_)
            | Self::NoPerson(_)
            | Self::NoSuchShell
            | Self::DescriptorsNotClosed(_)
            | Self::SignalsNotReset(_)
            | Self::NotTold(_)
            | Self::NotRun(_) => Reason::ShellNotStarted,
        }
    }
}

struct Prepared {
    program: process::Command,
    caught: CaughtSignals,
}

impl Prepared {
    fn new(program: process::Command) -> Result<Self, Failure> {
        let caught = CaughtSignals::begin().map_err(Failure::SignalsNotReset)?;
        Ok(Self { program, caught })
    }

    fn run(mut self) -> Failure {
        match self.caught.act_on_those_that_came() {
            Ok(()) => Failure::NotRun(become_the_program(self.program)),
            Err(cause) => Failure::SignalsNotReset(cause),
        }
    }
}

struct Teller<Tell> {
    way_back: WayBack,
    tell: Tell,
}

impl<Tell: FnOnce(&Report) -> io::Result<()>> Teller<Tell> {
    fn tell(self, outcome: Outcome) -> Result<(), Failure> {
        (self.tell)(&self.way_back.report(outcome)).map_err(Failure::NotTold)
    }

    fn tell_of(self, failure: Failure) -> Result<Infallible, Failure> {
        self.tell(Outcome::Fails(failure.reason()))?;
        Err(failure)
    }

    fn tell_and_run(self, prepared: Prepared) -> Result<Infallible, Failure> {
        self.tell(Outcome::Runs)?;
        Err(prepared.run())
    }
}

fn order_in<Order: DeserializeOwned>(variables: &mut Variables) -> Result<Order, Failure> {
    let text = variables
        .remove(OsStr::new(ORDER))
        .ok_or(Failure::NoOrder)?;
    serde_json::from_slice(text.as_encoded_bytes()).map_err(Failure::OrderNotRead)
}

fn enter(folder: &Path) -> Result<(), Failure> {
    env::set_current_dir(folder).map_err(Failure::FolderNotEntered)
}

fn shell_of(person: &Person, variables: Variables) -> process::Command {
    let mut shell = login_shell(&person.shell);
    shell.arg("-i").env_clear().envs(variables);
    shell
}

fn let_the_shell_run(
    shell: &mut process::Command,
    helper: &Path,
    order: &CommandOrder,
) -> Result<(), Failure> {
    let text = serde_json::to_string(order).map_err(Failure::OrderNotWritten)?;
    shell
        .env(ORDER, text)
        .env(PROGRAM_OF_THE_HELPER, helper)
        .args(["-c", LINE_OF_THE_SHELL]);
    Ok(())
}

fn prepared_shell(
    order: &ShellOrder,
    given: Variables,
    look_up: impl FnOnce() -> Result<Person, hanji_system::Failure>,
) -> Result<Prepared, Failure> {
    take_the_terminal_at_the_standard_input().map_err(Failure::NoTerminal)?;
    order.open_files.set().map_err(Failure::NoLimit)?;
    let person = look_up().map_err(Failure::NoPerson)?;
    close_what_this_program_did_not_open().map_err(Failure::DescriptorsNotClosed)?;
    let folder = folder_named(&order.folder, &person.home).ok_or(Failure::NoSuchFolder)?;
    enter(&folder)?;
    if !may_be_run(&person.shell) {
        return Err(Failure::NoSuchShell);
    }
    let mut shell = shell_of(&person, of_a_program(given, &person, &folder));
    if let Some(secret) = &order.agent_secret {
        shell
            .env(AGENT_SECRET, secret)
            .env(PROGRAM_OF_THE_HOLDER, &order.helper);
    }
    if let Wanted::Agent(command) = &order.wanted {
        let next = CommandOrder {
            way_back: order.way_back.clone(),
            folder,
            home: person.home,
            command: command.clone(),
        };
        let_the_shell_run(&mut shell, &order.helper, &next)?;
    }
    Prepared::new(shell)
}

fn prepared_command(order: CommandOrder, mut variables: Variables) -> Result<Prepared, Failure> {
    close_what_this_program_did_not_open().map_err(Failure::DescriptorsNotClosed)?;
    enter(&order.folder)?;
    let places = Places {
        home: order.home,
        folders: variables.get(OsStr::new("PATH")).map_or_default(|path| {
            env::split_paths(path)
                .map(|folder| order.folder.join(folder))
                .collect()
        }),
    };
    let Command { program, arguments } = order.command;
    let file = places
        .program_named(&program)
        .ok_or(Failure::NoSuchCommand)?;
    variables.remove(OsStr::new(PROGRAM_OF_THE_HELPER));
    variables.insert(FOLDER.into(), order.folder.into());
    let mut command = process::Command::new(file);
    command.args(arguments).env_clear().envs(variables);
    Prepared::new(command)
}

fn become_the_shell(
    look_up: impl FnOnce() -> Result<Person, hanji_system::Failure>,
    tell: impl FnOnce(&Report) -> io::Result<()>,
) -> Result<Infallible, Failure> {
    let mut variables = env::vars_os().collect();
    let order: ShellOrder = order_in(&mut variables)?;
    let teller = Teller {
        way_back: order.way_back.clone(),
        tell,
    };
    match (prepared_shell(&order, variables, look_up), &order.wanted) {
        (Ok(shell), Wanted::DrawerShell) => teller.tell_and_run(shell),
        (Ok(shell), Wanted::Agent(_)) => teller.tell_of(shell.run()),
        (Err(failure), Wanted::DrawerShell | Wanted::Agent(_)) => teller.tell_of(failure),
    }
}

fn become_the_command(tell: impl FnOnce(&Report) -> io::Result<()>) -> Result<Infallible, Failure> {
    let mut variables = env::vars_os().collect();
    let order: CommandOrder = order_in(&mut variables)?;
    let teller = Teller {
        way_back: order.way_back.clone(),
        tell,
    };
    match prepared_command(order, variables) {
        Ok(command) => teller.tell_and_run(command),
        Err(failure) => teller.tell_of(failure),
    }
}

#[must_use]
pub fn take(
    step: Step,
    look_up: impl FnOnce() -> Result<Person, hanji_system::Failure>,
    tell: impl FnOnce(&Report) -> io::Result<()>,
) -> Failure {
    let Err(failure) = match step {
        Step::Shell => become_the_shell(look_up, tell),
        Step::Command => become_the_command(tell),
    };
    failure
}
