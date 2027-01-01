use std::sync::mpsc::{Receiver, Sender};

use hanji_configuration::pipe::told::KeysNotTaken;
use hanji_configuration::quick_terminal::QuickTerminalOptions;

use super::canvas::Compositing;
use super::covers::Covers;
use super::quick_terminal::{Opened, Surroundings, open_hidden, tell_the_keys_not_taken};
use crate::both_windows::OtherWindow;
use crate::quick_terminal::asked::Asked;

pub struct QuickTerminalAtNeed {
    pub asked: Receiver<Asked>,
    pub to_the_main_app: Option<Sender<Vec<u8>>>,
    pub options: Option<QuickTerminalOptions>,
    pub not_opened_yet: Option<(Surroundings, OtherWindow, Covers)>,
    pub opened: Option<Opened>,
}

impl QuickTerminalAtNeed {
    pub fn do_what_was_asked(&mut self, compositing: &Compositing) {
        while let Ok(asked) = self.asked.try_recv() {
            if asked.needs_the_quick_terminal() {
                self.open(compositing);
            }
            match (&self.opened, asked) {
                (Some(opened), asked) => opened.ask(asked),
                (None, Asked::UseTheOptions(options)) => self.options = Some(options),
                (None, Asked::HoldTheKeys(keys)) => {
                    let not_taken = KeysNotTaken {
                        of_other_programs: Vec::new(),
                        without_use: keys.into_iter().map(|key| key.written).collect(),
                    };
                    tell_the_keys_not_taken(not_taken, self.to_the_main_app.as_ref());
                }
                (None, Asked::AskWindowsAgain | Asked::ShowOrHide) => {}
            }
        }
    }

    fn open(&mut self, compositing: &Compositing) {
        if let Some(options) = self.options
            && let Some(parts) = self.not_opened_yet.take()
        {
            self.opened = open_hidden(options, parts, compositing).ok();
        }
    }
}
