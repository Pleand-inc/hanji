use std::time::Instant;

use hanji_system::{Invocation, Program, PseudoTerminal};

use super::failure::Failure;
use super::helper::Step;
use super::order::{ORDER, ShellOrder, WayBack};
use super::run::Run;
use super::secret;
use super::table::{Begun, Programs};
use super::wanted::StartRequest;

impl Programs {
    fn start_the_helper(
        &self,
        order: &ShellOrder,
        pair: &mut PseudoTerminal,
    ) -> Result<Program, Failure> {
        let text = serde_json::to_string(order).map_err(Failure::NoOrder)?;
        let mut environment = self.settings.environment.clone();
        environment.insert(ORDER.into(), text.into());
        let helper = Invocation {
            program: self.settings.helper.clone(),
            arguments: vec![Step::Shell.word().into()],
            environment,
            folder: None,
        };
        pair.start(&helper, &self.settings.at_the_end_of_a_program)
            .map_err(Failure::NoHelper)
    }

    pub(super) fn begin(&mut self, request: StartRequest, now: Instant) -> Result<Begun, Failure> {
        let mut pair = PseudoTerminal::open(request.room.into()).map_err(Failure::NoPair)?;
        let secret = secret::draw()?;
        let agent_secret = secret::of_an_agent_that_is(&request.wanted)?;
        let is_a_command = agent_secret.is_some();
        let order = ShellOrder {
            way_back: WayBack {
                socket: self.settings.socket.clone(),
                secret: secret.clone(),
            },
            helper: self.settings.helper.clone(),
            open_files: self.settings.open_files,
            folder: request.folder,
            wanted: request.wanted,
            agent_secret: agent_secret.clone(),
        };
        let program = self.start_the_helper(&order, &mut pair)?;
        let run = self.takes_in(Run {
            terminal: Some(request.terminal),
            is_a_command,
            ..Run::that_starts((program, pair), Some(secret), now)
        });
        Ok(Begun {
            run,
            agent_secret,
            has_happened: None,
        })
    }
}
