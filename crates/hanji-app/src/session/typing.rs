use std::collections::{BTreeMap, VecDeque};

use hanji_configuration::definitions::Order as Command;
use hanji_configuration::options::OptionKey;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::{Clipboard, Key, KeyPhase, Modifier, ModifierKey, Told};
use hanji_configuration::request::TabRequest;
use hanji_protocol::numbers::TerminalNumber;
use hanji_protocol::paste::{MOST_BYTES_OF_A_PASTE, Paste};
use hanji_protocol::screen::Mode;
use hanji_protocol::viewer::{FromViewer, Input, InputSource};

use crate::computer::KnownTerminal;
use crate::contents::{Edge, modes_that_no_program_set};
use crate::keys::table::{CODE_OF_ENTER, CODE_OF_ESCAPE, CODE_OF_THE_ENTER_OF_THE_KEYPAD};
use crate::keys::{Forms, bytes_of, bytes_of_a_modifier, bytes_of_a_text};
use crate::menus::MenuItem;
use crate::name_field::FieldStep;
use crate::others::Others;
use crate::pasting::{
    SENTENCE_ABOUT_A_LARGE_PASTE, SENTENCE_ABOUT_A_PASTE_WITHOUT_A_TEXT,
    paths_for_the_distribution, paths_for_this_system,
};
use crate::session::pastes_into_fields::PasteIntoAField;
use crate::session::{Asked, Session};
use crate::text_field::{DoesInAField, TextField};

const CODES_OF_SHIFT: [u16; 2] = [56, 60];
const CODES_OF_CONTROL: [u16; 2] = [59, 62];
const CODES_OF_OPTION: [u16; 2] = [58, 61];
const MODIFIERS_THAT_CHANGE_A_KEY: [Modifier; 4] = [
    Modifier::Shift,
    Modifier::Control,
    Modifier::Option,
    Modifier::Command,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Taker {
    Terminal(TerminalNumber),
    Field,
    FindBar,
    CommandPalette,
    Panel,
    PlacesToPress,
    Nobody,
}

fn without_a_terminal(taker: Taker) -> Taker {
    match taker {
        Taker::Terminal(_) | Taker::Nobody => Taker::Nobody,
        Taker::Field
        | Taker::FindBar
        | Taker::CommandPalette
        | Taker::Panel
        | Taker::PlacesToPress => taker,
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum PressedKey {
    Letter(Box<Key>),
    Modifier(ModifierKey),
}

type InputOfATerminal = (InputSource, Vec<u8>);

#[derive(Clone, PartialEq, Eq, Debug)]
struct PasteOnItsWay {
    question: u32,
    terminal: TerminalNumber,
    typed_after_it: Vec<InputOfATerminal>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct PasteInQuestion {
    pub(super) question: u32,
    terminal: TerminalNumber,
    pub(super) paste: Paste,
    typed_after_it: Vec<InputOfATerminal>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub(super) struct Typing {
    pressed: BTreeMap<u16, (Taker, PressedKey)>,
    composition: Option<(Taker, String)>,
    taker_of_the_open_word: Option<Taker>,
    taker_of_the_ended_composition: Option<Taker>,
    pastes: Vec<PasteOnItsWay>,
    pub(super) pastes_into_fields: Vec<PasteIntoAField>,
    pub(super) what_waited: VecDeque<Told>,
    pub(super) is_catching_up: bool,
    pub(super) paste_in_question: Option<PasteInQuestion>,
}

impl Typing {
    pub(super) fn forget_what_was_on_its_way(&mut self) {
        self.pastes.clear();
    }

    pub(super) fn forget_the_terminals(&mut self) {
        self.pastes.clear();
        self.pastes_into_fields.clear();
        self.what_waited.clear();
        for (taker, _) in self.pressed.values_mut() {
            *taker = without_a_terminal(*taker);
        }
        self.taker_of_the_ended_composition =
            self.taker_of_the_ended_composition.map(without_a_terminal);
    }

    pub(super) fn close_the_question_of_a_paste(&mut self) {
        self.paste_in_question = None;
    }

    pub(super) fn waits_for_an_ended_composition(&self) -> bool {
        self.taker_of_the_ended_composition.is_some()
    }

    pub(super) fn has_a_composition_behind_a_paste(&self) -> bool {
        let mut pastes = self.pastes_into_fields.iter();
        pastes.any(PasteIntoAField::is_composed_behind)
    }

    fn is_composed_behind_a_paste_into(&self, taker: Taker) -> bool {
        let mut pastes = self.pastes_into_fields.iter();
        pastes.any(|paste| paste.taker == taker && paste.is_composed_behind())
    }

    pub(super) fn is_composing(&self) -> bool {
        self.composition.is_some()
    }

    pub(super) fn composition_of(&self, terminal: TerminalNumber) -> Option<&str> {
        self.composition
            .as_ref()
            .filter(|(taker, _)| *taker == Taker::Terminal(terminal))
            .map(|(_, text)| text.as_str())
    }
}

pub(super) fn has_no_modifier(key: &Key) -> bool {
    !MODIFIERS_THAT_CHANGE_A_KEY
        .iter()
        .any(|modifier| key.modifiers.hold(*modifier))
}

pub(super) fn is_a_plain_enter(key: &Key) -> bool {
    [CODE_OF_ENTER, CODE_OF_THE_ENTER_OF_THE_KEYPAD].contains(&key.code) && has_no_modifier(key)
}

fn is_a_plain_escape(key: &Key) -> bool {
    key.code == CODE_OF_ESCAPE && has_no_modifier(key)
}

fn ends_what_is_typed(key: &Key) -> bool {
    [
        CODE_OF_ENTER,
        CODE_OF_THE_ENTER_OF_THE_KEYPAD,
        CODE_OF_ESCAPE,
    ]
    .contains(&key.code)
}

fn modifier_of(code: u16) -> Option<Modifier> {
    [
        (CODES_OF_SHIFT, Modifier::Shift),
        (CODES_OF_CONTROL, Modifier::Control),
        (CODES_OF_OPTION, Modifier::Option),
    ]
    .into_iter()
    .find(|(codes, _)| codes.contains(&code))
    .map(|(_, modifier)| modifier)
}

impl Session {
    pub(super) fn forms_of(&self, terminal: TerminalNumber) -> Forms {
        let options = &self.configuration.runtime.layers().options;
        Forms {
            modes: self
                .computer
                .terminal(terminal)
                .map_or_else(modes_that_no_program_set, |known| known.contents.modes()),
            option_is_alt: options.option_key != Some(OptionKey::Characters),
        }
    }

    fn runs(&self, terminal: TerminalNumber) -> bool {
        self.computer
            .terminal(terminal)
            .is_some_and(KnownTerminal::runs)
    }

    pub(super) fn send_input(&mut self, terminal: TerminalNumber, input: InputOfATerminal) {
        let waits_for_a_paste = self
            .typing
            .pastes
            .iter_mut()
            .rfind(|paste| paste.terminal == terminal);
        if let Some(paste) = waits_for_a_paste {
            paste.typed_after_it.push(input);
        } else {
            self.send_input_at_once(terminal, input);
        }
    }

    fn send_input_at_once(&mut self, terminal: TerminalNumber, (source, bytes): InputOfATerminal) {
        let is_dropped = bytes.is_empty()
            || !self.runs(terminal)
            || self
                .app
                .notices
                .tells_that_input_was_refused(terminal, self.now);
        if is_dropped {
            return;
        }
        let known_refusals_with_input_full = self
            .computer
            .terminal(terminal)
            .map_or(0, |known| known.refusals_with_input_full);
        self.link.send(FromViewer::Input(Input {
            terminal,
            source,
            known_refusals_with_input_full,
            bytes,
        }));
    }

    pub(super) fn bring_the_view_back(&mut self, terminal: TerminalNumber) {
        if let Some(known) = self.computer.terminal_mut(terminal) {
            known.contents.scroll_to(Edge::End);
        }
    }

    fn type_into(&mut self, terminal: TerminalNumber, bytes: Vec<u8>) {
        if !bytes.is_empty() {
            self.note_what_is_dropped(terminal);
            self.bring_the_view_back(terminal);
            self.send_input(terminal, (InputSource::Typed, bytes));
        }
    }

    fn note_what_is_dropped(&mut self, terminal: TerminalNumber) {
        if self.runs(terminal) && !self.link.takes_input() && !self.shows_this_computer() {
            self.elsewhere.note_dropped_input();
        }
    }

    pub(super) fn take_a_key(&mut self, key: &Key) {
        match key.phase {
            KeyPhase::Press => {
                self.typing.taker_of_the_open_word = None;
                if self.takes_what_is_typed() {
                    let taker = self.press(key);
                    let pressed = PressedKey::Letter(Box::new(key.clone()));
                    self.typing.pressed.insert(key.code, (taker, pressed));
                }
            }
            KeyPhase::Repeat => {
                if let Some((taker, _)) = self.typing.pressed.get(&key.code) {
                    self.press_again(*taker, key);
                }
            }
            KeyPhase::Release => {
                if let Some((taker, _)) = self.typing.pressed.remove(&key.code) {
                    self.release(taker, &PressedKey::Letter(Box::new(key.clone())));
                }
            }
        }
    }

    fn takes_what_is_typed(&self) -> bool {
        self.app.takes_input() || self.typing.is_catching_up
    }

    fn press(&mut self, key: &Key) -> Taker {
        if self.has_a_question() {
            self.press_in_the_question(key);
            return Taker::Nobody;
        }
        if self.pointing.dragged().is_some() && is_a_plain_escape(key) {
            self.end_the_drag_of_a_tab();
            return Taker::Nobody;
        }
        if self.opened.is_some() {
            return Taker::Nobody;
        }
        if self.elsewhere.has_an_open_panel() {
            self.press_a_key_in_the_panel(key);
            return Taker::Panel;
        }
        if self.field.is_some() {
            self.press_in_the_field(key);
            return Taker::Field;
        }
        if self.press_in_the_command_palette(key) {
            return Taker::CommandPalette;
        }
        if self.press_in_the_find_bar(key) {
            return Taker::FindBar;
        }
        if self.configuration.runtime.is_from_every_app(key) {
            self.show_or_hide_the_quick_terminal();
            return Taker::Nobody;
        }
        if self.the_first_start_stands() {
            if self.takes_a_step_by(key) {
                return Taker::PlacesToPress;
            }
            self.press_in_the_first_start(key);
            return Taker::Nobody;
        }
        if let Some(order) = self.configuration.runtime.order_of(key) {
            self.run_as_a_key_does(order);
            return Taker::Nobody;
        }
        if key.modifiers.hold(Modifier::Command) {
            if let Some(item) = MenuItem::at(key) {
                self.choose(item);
            }
            return Taker::Nobody;
        }
        if self.are_the_settings_open {
            return self.press_in_the_settings(key);
        }
        self.focused_terminal()
            .filter(|_| self.find_bar.is_none())
            .map_or(Taker::Nobody, |terminal| self.press_in(terminal, key))
    }

    fn press_in_the_settings(&mut self, key: &Key) -> Taker {
        if self.takes_a_step_by(key) {
            return Taker::PlacesToPress;
        }
        if is_a_plain_escape(key) {
            self.close_the_settings();
        } else {
            self.presses_the_reached_place_by(key);
        }
        Taker::Nobody
    }

    pub(super) fn run_as_a_key_does(&mut self, order: Command) {
        if !self.closes_the_settings_by(&order) {
            self.configuration.runtime.run(order);
        }
    }

    fn press_in(&mut self, terminal: TerminalNumber, key: &Key) -> Taker {
        if self.runs(terminal) {
            self.note_a_key_for(terminal, key);
            let bytes = bytes_of(key, self.forms_of(terminal));
            self.type_into(terminal, bytes);
            return Taker::Terminal(terminal);
        }
        let can_be_started = self
            .computer
            .terminal(terminal)
            .is_some_and(KnownTerminal::can_be_started);
        if can_be_started && is_a_plain_enter(key) && self.link.takes_input() {
            self.start(terminal);
        }
        Taker::Nobody
    }

    fn press_again(&mut self, taker: Taker, key: &Key) {
        match taker {
            Taker::Terminal(terminal) => {
                self.note_a_key_for(terminal, key);
                let bytes = bytes_of(key, self.forms_of(terminal));
                self.type_into(terminal, bytes);
            }
            Taker::Field => {
                if self.field.is_some() && !self.has_a_question() {
                    self.press_in_the_field(key);
                }
            }
            Taker::FindBar => {
                if !self.has_a_question() && self.opened.is_none() {
                    self.press_in_the_find_bar(key);
                }
            }
            Taker::CommandPalette => {
                let is_covered = self.has_a_question() || self.opened.is_some();
                if !is_covered && !ends_what_is_typed(key) {
                    self.press_in_the_command_palette(key);
                }
            }
            Taker::Panel => {
                if self.elsewhere.has_a_field()
                    && !self.has_a_question()
                    && !ends_what_is_typed(key)
                {
                    self.press_a_key_in_the_panel(key);
                }
            }
            Taker::PlacesToPress => {
                if !self.has_a_question()
                    && self.opened.is_none()
                    && !self.elsewhere.has_an_open_panel()
                {
                    self.takes_a_step_by(key);
                }
            }
            Taker::Nobody => {}
        }
    }

    fn release(&mut self, taker: Taker, key: &PressedKey) {
        let Taker::Terminal(terminal) = taker else {
            return;
        };
        let forms = self.forms_of(terminal);
        let bytes = match key {
            PressedKey::Letter(key) => {
                let mut key = Key::clone(key);
                key.phase = KeyPhase::Release;
                bytes_of(&key, forms)
            }
            PressedKey::Modifier(key) => {
                bytes_of_a_modifier((*key, KeyPhase::Release), forms.modes)
            }
        };
        self.send_input(terminal, (InputSource::Typed, bytes));
    }

    pub(super) fn release_every_key(&mut self) {
        for (taker, key) in std::mem::take(&mut self.typing.pressed).into_values() {
            self.release(taker, &key);
        }
    }

    pub(super) fn take_a_modifier_key(&mut self, key: ModifierKey) {
        self.pointing.hold_the_modifiers(key.modifiers_after_it);
        let Some(modifier) = modifier_of(key.code) else {
            return;
        };
        let was_pressed = self.typing.pressed.remove(&key.code);
        if let Some((taker, _)) = was_pressed {
            self.release(taker, &PressedKey::Modifier(key));
            return;
        }
        if !key.modifiers_after_it.hold(modifier) || !self.app.takes_input() {
            return;
        }
        let is_taken_by_the_app =
            self.a_question_or_field_takes_the_keys() || self.opened.is_some();
        let taker = self
            .focused_terminal()
            .filter(|_| !is_taken_by_the_app)
            .map_or(Taker::Nobody, Taker::Terminal);
        if let Taker::Terminal(terminal) = taker {
            let modes = self.forms_of(terminal).modes;
            let bytes = bytes_of_a_modifier((key, KeyPhase::Press), modes);
            self.send_input(terminal, (InputSource::Typed, bytes));
        }
        let pressed = PressedKey::Modifier(key);
        self.typing.pressed.insert(key.code, (taker, pressed));
    }

    pub(super) fn a_question_or_field_takes_the_keys(&self) -> bool {
        self.has_a_question()
            || self.field.is_some()
            || self.find_bar.is_some()
            || self.command_palette.is_some()
            || self.has_an_open_panel()
    }

    pub(super) fn field_of(&mut self, taker: Taker) -> Option<&mut TextField> {
        match taker {
            Taker::Panel => {
                let others = self.elsewhere.others_mut();
                let named = others.and_then(Others::field);
                named.map(|named| &mut named.field)
            }
            Taker::Field => self.field.as_mut().map(|named| &mut named.field),
            Taker::CommandPalette => {
                let palette = self.command_palette.as_mut();
                palette.map(|palette| &mut palette.field)
            }
            Taker::FindBar => self.find_bar.as_mut().map(|bar| &mut bar.field),
            Taker::Terminal(_) | Taker::PlacesToPress | Taker::Nobody => None,
        }
    }

    pub(super) fn text_selected_in_a_field(&mut self) -> Option<String> {
        let taker = [
            Taker::Panel,
            Taker::Field,
            Taker::CommandPalette,
            Taker::FindBar,
        ]
        .into_iter()
        .find(|taker| self.field_of(*taker).is_some())?;
        let field = self.field_of(taker)?;
        Some(field.selected_text().to_owned())
    }

    pub(super) fn writes_in_the_field_of_the_panel(&mut self, key: &Key) -> bool {
        let does = DoesInAField::of(key).filter(|_| self.elsewhere.has_a_field());
        if let Some(does) = does {
            self.write_in_the_field_of(Taker::Panel, (does, key));
        }
        does.is_some()
    }

    pub(super) fn write_in_the_find_bar(&mut self, does: DoesInAField, key: &Key) {
        self.write_in_the_field_of(Taker::FindBar, (does, key));
    }

    pub(super) fn write_in_the_command_palette(&mut self, does: DoesInAField, key: &Key) {
        self.write_in_the_field_of(Taker::CommandPalette, (does, key));
    }

    fn write_in_the_field_of(&mut self, taker: Taker, (does, key): (DoesInAField, &Key)) {
        let Some(field) = self.field_of(taker) else {
            return;
        };
        match does {
            DoesInAField::Pastes => self.paste(),
            DoesInAField::Copies => self.copy(),
            DoesInAField::Cuts => {
                let cut = field.cut();
                if !cut.is_empty() {
                    self.write_the_clipboard(cut);
                }
            }
            DoesInAField::Edits(edit) => field.edit(edit),
            DoesInAField::Writes => field.insert(&key.text),
        }
    }

    fn taker_of_new_text(&self) -> Taker {
        if self.takes_what_is_typed() {
            self.taker_in_front()
        } else {
            Taker::Nobody
        }
    }

    pub(super) fn taker_in_front(&self) -> Taker {
        if self.has_a_question() || self.opened.is_some() {
            Taker::Nobody
        } else if self.elsewhere.has_an_open_panel() {
            Taker::Panel
        } else if self.field.is_some() {
            Taker::Field
        } else if self.command_palette.is_some() {
            Taker::CommandPalette
        } else if self.find_bar.is_some() {
            Taker::FindBar
        } else if self.are_the_settings_open || self.the_first_start_stands() {
            Taker::Nobody
        } else {
            self.focused_terminal()
                .map_or(Taker::Nobody, Taker::Terminal)
        }
    }

    pub(super) fn take_a_text(&mut self, text: &str) {
        let ended = self.typing.taker_of_the_ended_composition.take();
        let of_the_composition = self.typing.composition.take().map(|(taker, _)| taker);
        let was_ended_by_the_app = ended.is_some();
        let taker = ended
            .or(of_the_composition)
            .unwrap_or_else(|| self.taker_of_new_text());
        self.typing.taker_of_the_open_word = (!was_ended_by_the_app).then_some(taker);
        match taker {
            Taker::Terminal(terminal) => {
                self.person.begins_a_line_in(terminal, self.now);
                let bytes = bytes_of_a_text(text, self.forms_of(terminal).modes);
                if was_ended_by_the_app {
                    self.send_input_at_once(terminal, (InputSource::Typed, bytes));
                } else {
                    self.type_into(terminal, bytes);
                }
            }
            Taker::Field | Taker::FindBar | Taker::CommandPalette | Taker::Panel => {
                if let Some(field) = self.field_of(taker) {
                    field.insert(text);
                }
            }
            Taker::PlacesToPress | Taker::Nobody => {}
        }
    }

    pub(super) fn take_a_composition(&mut self, text: String) {
        if self.typing.taker_of_the_ended_composition.is_some() {
            if text.is_empty() {
                self.typing.taker_of_the_ended_composition = None;
            }
            return;
        }
        let before = self.typing.composition.take().map(|(taker, _)| taker);
        let taker = before.unwrap_or_else(|| self.taker_of_new_text());
        if let Some(field) = self.field_of(taker) {
            field.compose(&text);
        }
        if text.is_empty() {
            return;
        }
        if before.is_none()
            && let Taker::Terminal(terminal) = taker
        {
            self.bring_the_view_back(terminal);
        }
        self.typing.composition = Some((taker, text));
    }

    pub(super) fn end_the_composition(&mut self) {
        let has_an_open_word = self.typing.taker_of_the_open_word.take().is_some();
        let composition = self.typing.composition.take();
        let mut pastes = self.typing.pastes_into_fields.iter_mut();
        let ends_behind_a_paste = pastes.any(PasteIntoAField::ends_what_is_composed);
        if has_an_open_word || composition.is_some() || ends_behind_a_paste {
            self.orders.push(Order::EndTheComposition);
        }
        if let Some((taker, _)) = composition {
            self.typing.taker_of_the_ended_composition = Some(taker);
        }
    }

    pub(super) fn end_the_composition_before_a_question(&mut self) {
        if self.has_a_question() {
            self.end_the_composition();
        }
    }

    pub(super) fn drop_the_input_for_what_is_gone(&mut self) {
        let focused = self.focused_terminal().map(Taker::Terminal);
        let of_the_composition = self.typing.composition.as_ref().map(|(taker, _)| *taker);
        let writes_elsewhere = of_the_composition
            .or(self.typing.taker_of_the_open_word)
            .is_some_and(|taker| match taker {
                Taker::Field | Taker::FindBar | Taker::CommandPalette | Taker::Panel => false,
                Taker::Terminal(_) | Taker::PlacesToPress | Taker::Nobody => Some(taker) != focused,
            });
        if writes_elsewhere {
            self.end_the_composition();
        }
        let quick_terminal = self.quick_terminal();
        let is_there = |taker: Taker| match taker {
            Taker::Terminal(terminal) => {
                self.computer.holds_the_terminal(terminal) || quick_terminal == Some(terminal)
            }
            Taker::Field
            | Taker::FindBar
            | Taker::CommandPalette
            | Taker::Panel
            | Taker::PlacesToPress
            | Taker::Nobody => true,
        };
        let typing = &mut self.typing;
        typing
            .pastes
            .retain(|paste| is_there(Taker::Terminal(paste.terminal)));
        typing.pressed.retain(|_, (taker, _)| is_there(*taker));
        if typing
            .paste_in_question
            .as_ref()
            .is_some_and(|held| !is_there(Taker::Terminal(held.terminal)))
        {
            typing.paste_in_question = None;
        }
        if typing
            .taker_of_the_ended_composition
            .is_some_and(|taker| !is_there(taker))
        {
            typing.taker_of_the_ended_composition = Some(Taker::Nobody);
        }
    }

    pub(super) fn close_the_field(&mut self) {
        if self.field.take().is_some() {
            self.drop_the_composition_of(Taker::Field);
        }
    }

    pub(super) fn drop_the_composition_of_the_find_bar(&mut self) {
        self.drop_the_composition_of(Taker::FindBar);
    }

    pub(super) fn drop_the_composition_of_the_command_palette(&mut self) {
        self.drop_the_composition_of(Taker::CommandPalette);
    }

    fn drop_the_composition_of(&mut self, taker: Taker) {
        let composition = &self.typing.composition;
        let is_shown = composition.as_ref().is_some_and(|(held, _)| *held == taker);
        if is_shown || self.typing.is_composed_behind_a_paste_into(taker) {
            self.end_the_composition();
            self.typing.taker_of_the_ended_composition = Some(Taker::Nobody);
            let of_this_field = self.typing.pastes_into_fields.iter_mut();
            of_this_field
                .filter(|paste| paste.taker == taker)
                .for_each(PasteIntoAField::forget_what_was_composed);
        }
    }

    fn press_in_the_field(&mut self, key: &Key) {
        if let Some(does) = DoesInAField::of(key) {
            return self.write_in_the_field_of(Taker::Field, (does, key));
        }
        let Some(field) = &self.field else {
            return;
        };
        let tab = field.tab;
        match field.step_at(key) {
            FieldStep::StaysOpen => {}
            FieldStep::Closes => self.close_the_field(),
            FieldStep::Saves(name) => {
                self.close_the_field();
                if let Some(change) = self.change_for(&TabRequest::Name { tab, name }) {
                    self.ask_for_a_change(change, Asked::ForAName);
                }
            }
        }
    }

    pub(super) fn paste(&mut self) {
        let taker = self.taker_of_new_text();
        self.end_the_composition();
        let can_take_it = match taker {
            Taker::Terminal(terminal) => {
                self.note_what_is_dropped(terminal);
                self.runs(terminal) && self.link.takes_input()
            }
            Taker::Panel => self.elsewhere.has_a_field(),
            Taker::Field | Taker::FindBar | Taker::CommandPalette => true,
            Taker::PlacesToPress | Taker::Nobody => false,
        };
        if !can_take_it {
            return;
        }
        let question = self.next_number_for_the_window();
        if let Taker::Terminal(terminal) = taker {
            self.typing.pastes.push(PasteOnItsWay {
                question,
                terminal,
                typed_after_it: Vec::new(),
            });
        } else if let Some(field) = self.field_of(taker) {
            field.wait_for_the_answer_to(question);
            let paste = PasteIntoAField::asked_by(question, taker);
            self.typing.pastes_into_fields.push(paste);
        }
        self.orders.push(Order::ReadTheClipboard {
            question,
            most_bytes: u32::try_from(MOST_BYTES_OF_A_PASTE).unwrap_or(u32::MAX),
        });
    }

    fn paths_for(&self, terminal: TerminalNumber, files: &[String]) -> String {
        let terminal = self.computer.terminal(terminal);
        terminal.and_then(KnownTerminal::distribution).map_or_else(
            || paths_for_this_system(files),
            |distribution| paths_for_the_distribution(distribution, files),
        )
    }

    fn text_to_paste(
        &mut self,
        holds: Clipboard,
        paths: impl FnOnce(&Self, &[String]) -> String,
    ) -> Option<String> {
        let text = match holds {
            Clipboard::Text(text) => text,
            Clipboard::Files(files) => paths(self, &files),
            Clipboard::NeitherTextNorFiles => {
                self.tell_why_nothing_was_pasted(SENTENCE_ABOUT_A_PASTE_WITHOUT_A_TEXT);
                return None;
            }
            Clipboard::MoreThanAskedFor => {
                self.tell_why_nothing_was_pasted(SENTENCE_ABOUT_A_LARGE_PASTE);
                return None;
            }
        };
        if text.len() > MOST_BYTES_OF_A_PASTE {
            self.tell_why_nothing_was_pasted(SENTENCE_ABOUT_A_LARGE_PASTE);
            return None;
        }
        Some(text)
    }

    pub(super) fn take_the_clipboard(&mut self, question: u32, holds: Clipboard) {
        let of_this_question = |asked: u32| asked == question;
        let mut into_fields = self.typing.pastes_into_fields.iter();
        if let Some(place) = into_fields.position(|paste| of_this_question(paste.question)) {
            let paste = self.typing.pastes_into_fields.remove(place);
            let text = self.text_to_paste(holds, |_, files| paths_for_this_system(files));
            return self.paste_into_its_field(paste, text);
        }
        let mut pastes = self.typing.pastes.iter();
        let Some(place) = pastes.position(|paste| of_this_question(paste.question)) else {
            return;
        };
        let PasteOnItsWay {
            terminal,
            typed_after_it,
            ..
        } = self.typing.pastes.remove(place);
        let paths = |session: &Self, files: &[String]| session.paths_for(terminal, files);
        if let Some(text) = self.text_to_paste(holds, paths) {
            self.paste_or_ask(PasteInQuestion {
                question,
                terminal,
                paste: Paste::of(&text),
                typed_after_it,
            });
        } else {
            self.send_what_was_typed_after(terminal, typed_after_it);
        }
    }

    pub(super) fn tell_why_nothing_was_pasted(&mut self, sentence: &str) {
        self.app
            .notices
            .tell_what_happened(sentence.to_owned(), self.now);
    }

    fn is_marked(&self, terminal: TerminalNumber) -> bool {
        self.forms_of(terminal).modes.set.hold(Mode::PasteIsMarked)
    }

    fn paste_or_ask(&mut self, held: PasteInQuestion) {
        let asks_first = held.paste.needs_marks() && !self.is_marked(held.terminal);
        if asks_first && self.typing.paste_in_question.is_none() {
            self.typing.paste_in_question = Some(held);
            return;
        }
        self.send_a_paste(held.terminal, &held.paste);
        self.send_what_was_typed_after(held.terminal, held.typed_after_it);
    }

    fn send_a_paste(&mut self, terminal: TerminalNumber, paste: &Paste) {
        if !paste.is_empty() {
            self.person.begins_a_line_in(terminal, self.now);
            let bytes = paste.bytes(self.is_marked(terminal));
            self.bring_the_view_back(terminal);
            self.send_input_at_once(terminal, (InputSource::Typed, bytes));
        }
    }

    fn send_what_was_typed_after(
        &mut self,
        terminal: TerminalNumber,
        inputs: Vec<InputOfATerminal>,
    ) {
        for input in inputs {
            self.send_input_at_once(terminal, input);
        }
    }

    pub(super) fn answer_the_question_of_a_paste(&mut self, is_confirmed: bool) {
        let Some(held) = self.typing.paste_in_question.take() else {
            return;
        };
        if is_confirmed {
            self.send_a_paste(held.terminal, &held.paste);
        }
        self.send_what_was_typed_after(held.terminal, held.typed_after_it);
    }
}
