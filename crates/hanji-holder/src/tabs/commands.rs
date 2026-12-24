use hanji_protocol::numbers::{Room, TerminalNumber};
use hanji_protocol::tabs::Command;

use super::sessions::command_that_continues;
use crate::programs;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Plan {
    pub folder: String,
    pub start: Command,
    pub resume: Option<Command>,
}

#[derive(Debug)]
pub struct NextCommand {
    pub command: Command,
    pub session_to_use: Option<String>,
}

impl Plan {
    pub fn next_command(&self, session: Option<&str>) -> NextCommand {
        match (session, &self.resume) {
            (Some(session), Some(resume)) => NextCommand {
                command: command_that_continues(session, resume),
                session_to_use: Some(session.to_owned()),
            },
            (None, _) | (_, None) => NextCommand {
                command: self.start.clone(),
                session_to_use: None,
            },
        }
    }

    pub fn shell_in(&self, terminal: TerminalNumber, room: Room) -> programs::StartRequest {
        programs::StartRequest {
            terminal: programs::TerminalNumber(terminal.0),
            wanted: programs::Wanted::DrawerShell,
            folder: self.folder.clone(),
            room: programs::Room {
                columns: room.size.columns,
                rows: room.size.rows,
                cell_width: room.width_of_a_cell,
                cell_height: room.height_of_a_cell,
            },
        }
    }
}

pub fn agent_wanted(command: Command) -> programs::Wanted {
    programs::Wanted::Agent(programs::Command {
        program: command.program,
        arguments: command.arguments,
    })
}
