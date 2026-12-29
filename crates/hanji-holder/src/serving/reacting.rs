use hanji_protocol::numbers::TerminalNumber;

use super::engine::Engine;
use super::holder::Holder;
use super::pending::MadeBy;
use crate::log::Event;
use crate::programs::{self, Answer, Failure, Reason, StartRequest};
use crate::tabs::{Act, Reaction, Saving, StartFailure};

impl<E: Engine> Holder<E> {
    pub(super) fn react(&mut self, reaction: Reaction) {
        self.react_to_what(reaction, MadeBy::TheHolder);
    }

    pub(super) fn react_to_what(&mut self, reaction: Reaction, made_by: MadeBy) {
        for act in reaction.acts {
            match act {
                Act::Start(request) => self.begin_a_start(request),
                Act::Close(terminal) => self.close_the_terminal(terminal),
            }
        }
        if reaction.list_changed {
            for connection in self
                .connections
                .values_mut()
                .filter(|connection| connection.is_attached())
            {
                connection.pending.list(made_by);
            }
        }
        for terminal in reaction.terminals_changed {
            self.terminal_changed(terminal, made_by);
        }
        match reaction.saving {
            Some(Saving::BeforeTheAnswers) => {
                self.saves.hold(reaction.answers);
                return;
            }
            Some(Saving::WithinASecond) => self.saves.something_changed(),
            None => {}
        }
        for answered in reaction.answers {
            self.answer(
                (answered.to, answered.answer.request),
                answered.answer.outcome,
            );
        }
    }

    fn begin_a_start(&mut self, request: StartRequest) {
        let of_the_program = request.terminal;
        let terminal = TerminalNumber(of_the_program.0);
        if let Err(failure) = self.terminals.begin(terminal, request.room) {
            self.start_failed(terminal, failure);
            return;
        }
        match self.programs.start(request, self.now) {
            Ok(Answer::Begun(begun)) => {
                self.tabs.begun(terminal, begun.agent_secret);
                if let Some(process) = self.programs.process_of(of_the_program) {
                    self.processes
                        .began(process, self.tabs.whose_agent_is_in(terminal));
                    self.keep_the_quick_shell_out_of_the_records();
                }
                if let Some(happened) = begun.has_happened {
                    self.take_what_happened(&happened);
                }
            }
            Ok(Answer::AlreadyStarting | Answer::AlreadyRunning) => {
                self.terminals.start_failed(terminal);
            }
            Err(failure) => {
                self.log.write(match failure {
                    Failure::TooManyTerminals => Event::LimitReached {
                        limit: "no-terminal",
                    },
                    Failure::NoPair(_)
                    | Failure::NoSecret(_)
                    | Failure::NoOrder(_)
                    | Failure::NoHelper(_)
                    | Failure::NoPerson(_)
                    | Failure::FolderMissing
                    | Failure::NotStarted(_) => Event::RequestFailed {
                        result: failure.reason().name(),
                        error: failure.of_the_system().map(Into::into),
                    },
                });
                self.terminals.start_failed(terminal);
                let reaction = self.tabs.start_failed(terminal, failure.reason().into());
                self.react(reaction);
            }
        }
    }

    fn start_failed(&mut self, terminal: TerminalNumber, failure: StartFailure) {
        self.log.write(Event::RequestFailed {
            result: match failure {
                StartFailure::SizeRefused => "size-refused",
                StartFailure::NoMemory => "no-memory",
                StartFailure::FolderMissing => Reason::FolderMissing.name(),
                StartFailure::CommandMissing => Reason::CommandMissing.name(),
                StartFailure::ShellNotStarted => Reason::ShellNotStarted.name(),
                StartFailure::StartTimedOut => Reason::StartTimedOut.name(),
                StartFailure::NoTerminal => Reason::NoTerminal.name(),
            },
            error: None,
        });
        let reaction = self.tabs.start_failed(terminal, failure);
        self.react(reaction);
    }

    fn close_the_terminal(&mut self, terminal: TerminalNumber) {
        self.programs
            .close(programs::TerminalNumber(terminal.0), self.now);
        self.terminals.close(terminal);
        self.sizes_tried.remove(&terminal);
        for connection in self.connections.values_mut() {
            connection.terminal_is_gone(terminal);
        }
    }
}
