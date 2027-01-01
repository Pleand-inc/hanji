use hanji_configuration::command_palette::{
    CommandPalette, ListedCommand, PaletteOfTheWindow, is_an_expression,
};
use hanji_configuration::definitions::Order as Command;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::{Area, Size};
use hanji_configuration::pipe::told::{Key, KeyPhase, Modifier, Mouse};

use crate::keys::table::{CODE_OF_ESCAPE, CODE_OF_THE_DOWN_ARROW, CODE_OF_THE_UP_ARROW};
use crate::menus::MenuItem;
use crate::session::Session;
use crate::session::expressions::AnswerToTheField;
use crate::session::pointing::reaching::{PlaceInThePalette, Reached};
use crate::session::typing::{has_no_modifier, is_a_plain_enter};
use crate::text_field::{DoesInAField, PartsOfTheField, TextField};

const DISTANCE_FROM_THE_UPPER_EDGE: f32 = 72.0;
const LEAST_DISTANCE_FROM_AN_EDGE: f32 = 24.0;
const GREATEST_HEIGHT: f32 = 344.0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct OpenPalette {
    pub(super) field: TextField,
    pub(super) answer: AnswerToTheField,
    text: String,
    chosen: usize,
    last_told: Option<String>,
    scrolls_to_the_chosen: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InThePalette {
    ChoosesTheNext,
    ChoosesTheOneBefore,
    Runs,
    Closes,
    Writes(DoesInAField),
}

impl InThePalette {
    fn of(key: &Key) -> Option<Self> {
        if is_a_plain_enter(key) {
            return Some(Self::Runs);
        }
        match key.code {
            CODE_OF_THE_DOWN_ARROW if has_no_modifier(key) => Some(Self::ChoosesTheNext),
            CODE_OF_THE_UP_ARROW if has_no_modifier(key) => Some(Self::ChoosesTheOneBefore),
            CODE_OF_ESCAPE if has_no_modifier(key) => Some(Self::Closes),
            _ => DoesInAField::of(key).map(Self::Writes),
        }
    }
}

impl Default for OpenPalette {
    fn default() -> Self {
        Self {
            field: TextField::for_a_command_or_an_expression(),
            answer: AnswerToTheField::default(),
            text: String::new(),
            chosen: 0,
            last_told: None,
            scrolls_to_the_chosen: false,
        }
    }
}

impl OpenPalette {
    pub(super) fn parts(&self) -> PartsOfTheField {
        self.field.parts()
    }

    pub(super) fn selected_text(&self) -> &str {
        self.field.selected_text()
    }

    fn follows_a_new_text(&mut self) -> bool {
        let text = self.field.text_with_the_composition();
        let is_new = text != self.text;
        if is_new {
            self.answer = self.answer.after_a_change_to(&text);
            self.text = text;
            self.chosen = 0;
            self.scrolls_to_the_chosen = false;
        }
        is_new
    }

    fn choose(&mut self, place: usize) {
        self.chosen = place;
        self.scrolls_to_the_chosen = true;
    }

    fn sentence_about_the_chosen(&mut self, found: &[ListedCommand]) -> Option<String> {
        let chosen = found.get(self.chosen);
        let name = chosen.map(|command| command.name.clone());
        let is_another = name != self.last_told;
        self.last_told = name;
        chosen
            .filter(|_| is_another)
            .map(|command| command.title.clone())
    }
}

impl Session {
    pub(super) fn open_or_close_the_command_palette(&mut self) {
        if self.command_palette.is_some() {
            self.close_the_command_palette();
        } else if !self.something_waits_for_the_person() {
            self.end_what_goes_on_in_the_window();
            self.laid_out.go_to_the_start_of(PartName::CommandPalette);
            self.command_palette = Some(OpenPalette::default());
        }
    }

    pub(super) fn close_the_command_palette(&mut self) {
        if self.command_palette.take().is_some() {
            self.drop_the_input_of_the_command_palette();
        }
    }

    pub(super) fn something_waits_for_the_person(&self) -> bool {
        self.has_a_question()
            || self.opened.is_some()
            || self.waits_for_the_fonts.is_some()
            || self.elsewhere.has_an_open_panel()
            || self.the_first_start_stands()
    }

    pub(super) fn close_the_palette_for_what_waits(&mut self) {
        if self.something_waits_for_the_person() {
            self.close_the_command_palette();
        }
    }

    pub(super) fn follow_the_text_of_the_palette(&mut self) {
        let palette = self.command_palette.as_mut();
        if palette.is_some_and(OpenPalette::follows_a_new_text) {
            self.laid_out.go_to_the_start_of(PartName::CommandPalette);
        }
    }

    fn commands_found(&mut self) -> Vec<ListedCommand> {
        self.follow_the_text_of_the_palette();
        let Some(palette) = &mut self.command_palette else {
            return Vec::new();
        };
        if is_an_expression(&palette.text) {
            return Vec::new();
        }
        let mut found = self.configuration.runtime.layers().commands_to_find();
        found.retain(|command| command.is_found_by(&palette.text));
        palette.chosen = palette.chosen.min(found.len().saturating_sub(1));
        found
    }

    pub(super) fn show_the_palette_to_the_configuration(&mut self) {
        let commands = self.commands_found();
        let shown = if let Some(palette) = &mut self.command_palette {
            if let Some(sentence) = palette.sentence_about_the_chosen(&commands) {
                self.orders.push(Order::Announce(sentence));
            }
            PaletteOfTheWindow::Open(CommandPalette {
                text: palette.text.clone(),
                chosen: palette.chosen,
                commands,
                answer: palette.answer.shown_at(self.now),
            })
        } else if self.something_waits_for_the_person() {
            PaletteOfTheWindow::CannotOpen
        } else {
            PaletteOfTheWindow::Closed
        };
        self.configuration.runtime.set_the_command_palette(shown);
    }

    fn choose_after(&mut self, place_after: impl FnOnce(usize) -> usize) {
        let last = self.commands_found().len().saturating_sub(1);
        if let Some(palette) = &mut self.command_palette {
            palette.choose(place_after(palette.chosen).min(last));
        }
    }

    pub(super) fn choose_the_command_under(&mut self, mouse: Mouse) {
        let reached = self.reached_by_a_press_at((mouse.point, mouse.modifiers));
        let is_on_a_command = reached == Reached::InThePalette(PlaceInThePalette::Command);
        if !is_on_a_command || !self.app.takes_input() {
            return;
        }
        let commands = self.commands_found();
        let order = self.laid_out.plan.as_ref().and_then(|plan| {
            let place = (PartName::CommandPalette, mouse.point);
            plan.order_at(&self.laid_out.layout, place)
        });
        let chosen = order.and_then(|order| {
            commands
                .iter()
                .position(|command| order.runs_without_a_value(&command.name))
        });
        if let (Some(palette), Some(chosen)) = (&mut self.command_palette, chosen) {
            palette.chosen = chosen;
            palette.last_told = commands.get(chosen).map(|command| command.name.clone());
        }
    }

    fn run_the_chosen_command(&mut self) {
        let commands = self.commands_found();
        let chosen = self.command_palette.as_ref().map(|palette| palette.chosen);
        let Some(command) = chosen.and_then(|chosen| commands.into_iter().nth(chosen)) else {
            return;
        };
        self.close_the_command_palette();
        self.run_as_a_key_does(Command {
            command: command.name,
            arguments: Vec::new(),
        });
    }

    pub(super) fn press_in_the_command_palette(&mut self, key: &Key) -> bool {
        if self.command_palette.is_none() {
            return false;
        }
        match InThePalette::of(key) {
            Some(InThePalette::ChoosesTheNext) => self.choose_after(|place| place + 1),
            Some(InThePalette::ChoosesTheOneBefore) => {
                self.choose_after(|place| place.saturating_sub(1));
            }
            Some(InThePalette::Runs) => {
                if key.phase != KeyPhase::Repeat && !self.run_the_expression() {
                    self.run_the_chosen_command();
                }
            }
            Some(InThePalette::Closes) => self.close_the_command_palette(),
            Some(InThePalette::Writes(does)) => self.write_in_the_command_palette(does, key),
            None => return !self.gives_way_to(key),
        }
        true
    }

    fn gives_way_to(&mut self, key: &Key) -> bool {
        let runtime = &self.configuration.runtime;
        let is_bound = runtime.binds(key) || runtime.is_from_every_app(key);
        let item = MenuItem::at(key).filter(|_| key.modifiers.hold(Modifier::Command));
        let gives_way = is_bound || item.is_some_and(|item| !item.acts_on_a_field());
        if gives_way {
            self.close_the_command_palette();
        } else if let Some(item) = item {
            self.choose(item);
        }
        gives_way
    }

    pub(super) fn area_of_the_command_palette(&self) -> Option<Area> {
        self.command_palette.as_ref()?;
        let plan = self.laid_out.plan.as_ref()?;
        plan.tree(PartName::CommandPalette)?;
        let Size {
            width: across,
            height: down,
        } = plan.size;
        let widest = (across - 2.0 * LEAST_DISTANCE_FROM_AN_EDGE).max(0.0);
        let highest = (down - DISTANCE_FROM_THE_UPPER_EDGE - LEAST_DISTANCE_FROM_AN_EDGE)
            .clamp(0.0, GREATEST_HEIGHT);
        let width = plan
            .width_wanted_by(PartName::CommandPalette)
            .map_or(widest, |wanted| wanted.min(widest));
        let height = plan
            .height_wanted_by(PartName::CommandPalette)
            .map_or(highest, |wanted| wanted.min(highest));
        Some(Area {
            x: ((across - width) / 2.0).floor(),
            y: DISTANCE_FROM_THE_UPPER_EDGE,
            width,
            height,
        })
    }

    pub(super) fn show_the_row_of_the_chosen_command(&mut self) {
        let runtime = &self.configuration.runtime;
        let is_being_built = runtime.draws() || runtime.wants_a_frame();
        let scrolls = self
            .command_palette
            .as_ref()
            .is_some_and(|palette| palette.scrolls_to_the_chosen);
        if !scrolls || is_being_built {
            return;
        }
        let commands = self.commands_found();
        let Some(palette) = &mut self.command_palette else {
            return;
        };
        palette.scrolls_to_the_chosen = false;
        let row = commands.get(palette.chosen).and_then(|command| {
            let place = (PartName::CommandPalette, command.name.as_str());
            let plan = self.laid_out.plan.as_ref()?;
            plan.place_that_runs(&self.laid_out.layout, place)
        });
        if let Some(row) = row {
            self.laid_out.show_over_the_window(&row);
        }
    }
}
