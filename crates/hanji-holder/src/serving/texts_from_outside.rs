use hanji_protocol::answer::{InputRefusal, Outcome, Refusal};
use hanji_protocol::paste::{MOST_BYTES_OF_A_PASTE, Paste};
use hanji_protocol::viewer::SendText;

use super::engine::Engine;
use super::holder::Holder;
use super::kept_engine::{AskedForms, KeptEngine};
use crate::log::Event;
use crate::tabs::ConnectionNumber;

const ENTER: &[u8] = b"\r";
const ENTER_AS_A_SEQUENCE: &[u8] = b"\x1B[13u";

pub fn paste_that_holds_something(text: &str) -> Result<Paste, Refusal> {
    if text.len() > MOST_BYTES_OF_A_PASTE {
        return Err(Refusal::TextTooLong);
    }
    let paste = Paste::of(text).without_the_line_ends_at_its_end();
    if paste.is_white_space_alone() {
        return Err(Refusal::TextEmpty);
    }
    Ok(paste)
}

fn with_its_enter(paste: &Paste, forms: AskedForms) -> Result<Vec<u8>, Refusal> {
    if paste.needs_marks() && !forms.paste_is_marked {
        return Err(Refusal::PasteNotMarked);
    }
    let enter = if forms.each_key_is_a_sequence {
        ENTER_AS_A_SEQUENCE
    } else {
        ENTER
    };
    let mut bytes = paste.bytes(forms.paste_is_marked);
    bytes.extend_from_slice(enter);
    Ok(bytes)
}

impl<E: Engine> Holder<E> {
    pub(super) fn take_a_text_from_outside(&mut self, message: &SendText, by: ConnectionNumber) {
        let asker = (by, message.request);
        match self.give_a_text(&message.session, &message.text) {
            Ok(bytes) => {
                self.log.write(Event::TextTaken {
                    session: message.session.clone(),
                    bytes,
                });
                self.answer(asker, Outcome::Accepted);
            }
            Err(refusal) => self.refuse(asker, refusal),
        }
    }

    fn give_a_text(&mut self, session: &str, text: &str) -> Result<usize, Refusal> {
        let paste = paste_that_holds_something(text)?;
        let terminal = self.tabs.terminal_that_takes_a_text_for(session)?;
        let forms = self
            .terminals
            .in_place(terminal)
            .map_or_default(KeptEngine::asked_forms);
        let bytes = with_its_enter(&paste, forms)?;
        self.give_to_the_program_in(terminal, &bytes)
            .map_err(|refusal| match refusal {
                InputRefusal::NotRunning => Refusal::NotRunning,
                InputRefusal::InputFull => Refusal::InputFull,
            })?;
        Ok(paste.text().len())
    }
}
