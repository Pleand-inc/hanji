use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::shapes::LooksPointedAt;
use hanji_configuration::view::TerminalOfATab;
use hanji_engine::unicode::{cells_of, joins};
use hanji_protocol::numbers::TerminalNumber;

use crate::accessibility::{ActOfAPress, ActsOfPresses};
use crate::app::FIRST_NUMBER_OF_OTHER_ELEMENTS;
use crate::block::PlacedBlock;
use crate::computer::InPlaceOfAProgram;
use crate::contents::Contents;
use crate::drawing::composition::Composition;
use crate::drawing::notice::Side;
use crate::drawing::scene::Scene;
use crate::drawing::screen::Screen;
use crate::drawing::terminal::ShownTerminal;
use crate::others::placed_panel::PlacedPanel;
use crate::selecting::in_view;
use crate::session::Session;
use crate::session::pointing::reaching::PointedAt;

const NUMBER_OF_THE_AGENT_TERMINAL: u32 = 4;
const NUMBER_OF_THE_DRAWER: u32 = 5;
const NAME_OF_THE_DRAWER: &str = "서랍";
const NAME_OF_THE_QUICK_TERMINAL: &str = "빠른 터미널";

fn number_of(which: TerminalOfATab) -> u32 {
    match which {
        TerminalOfATab::Agent => NUMBER_OF_THE_AGENT_TERMINAL,
        TerminalOfATab::Drawer => NUMBER_OF_THE_DRAWER,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Level {
    OfTheWindow,
    OverTheWindow,
    OverItsTexts,
}

impl Level {
    fn of(part: PartName) -> Self {
        match part {
            PartName::Window | PartName::TabBar | PartName::AgentList => Self::OfTheWindow,
            PartName::FindBar | PartName::Settings | PartName::FirstStart => Self::OverTheWindow,
            PartName::CommandPalette => Self::OverItsTexts,
        }
    }
}

#[must_use]
pub(super) fn composition_of(text: &str) -> Composition {
    let mut composition = Composition::default();
    let mut cluster: Vec<char> = Vec::new();
    let mut end = |cluster: &mut Vec<char>| {
        if !cluster.is_empty() {
            let text: String = cluster.iter().collect();
            composition.push(cells_of(cluster), &text);
            cluster.clear();
        }
    };
    for letter in text.chars() {
        if !joins(&cluster, letter) {
            end(&mut cluster);
        }
        cluster.push(letter);
    }
    end(&mut cluster);
    composition
}

impl Session {
    pub(super) fn shown_terminal(&self, terminal: TerminalNumber) -> Option<&ShownTerminal> {
        let (which, ..) = self
            .terminals_in_the_window()
            .into_iter()
            .find(|(_, held, _)| *held == terminal)?;
        let number = number_of(which);
        self.app
            .scene
            .terminals
            .iter()
            .find(|shown| shown.number == number)
    }

    fn name_of(&self, which: TerminalOfATab) -> String {
        if self.is_the_quick_terminal() {
            return NAME_OF_THE_QUICK_TERMINAL.to_owned();
        }
        let name = self
            .shown
            .and_then(|tab| self.computer.tab(tab))
            .map_or("", |tab| tab.name.as_str());
        match which {
            TerminalOfATab::Agent => name.to_owned(),
            TerminalOfATab::Drawer => format!("{name} {NAME_OF_THE_DRAWER}"),
        }
    }

    fn terminal_to_draw(
        &self,
        (which, terminal, area): (TerminalOfATab, TerminalNumber, Area),
    ) -> ShownTerminal {
        let known = self.computer.terminal(terminal);
        let has_a_screen = known.is_some_and(|known| match known.in_place_of_the_program(which) {
            InPlaceOfAProgram::InsteadOfItsScreen(_) => false,
            InPlaceOfAProgram::Nothing | InPlaceOfAProgram::BelowItsLastScreen(_) => true,
        });
        let contents = known.map(|known| &known.contents).filter(|_| has_a_screen);
        let marks = self.marks_in(terminal);
        let shown_in = |span| contents.and_then(|contents| in_view(span, contents));
        ShownTerminal {
            number: number_of(which),
            label: self.name_of(which),
            area,
            screen: contents.map_or_else(Screen::default, Contents::as_drawn),
            selection: contents.and_then(|contents| {
                self.selection
                    .filter(|selected| selected.terminal == terminal)?
                    .in_view(contents)
            }),
            link_under_the_pointer: self
                .pointing
                .link_in(terminal)
                .and_then(|link| shown_in(link.span)),
            matches: marks.in_view.into_iter().filter_map(shown_in).collect(),
            current_match: marks.current.and_then(shown_in),
            composition: self
                .typing
                .composition_of(terminal)
                .map_or_else(Composition::default, composition_of),
            is_focused: which == self.focus(),
            is_lost: self.is_lost,
        }
    }

    fn side_of_every_notice_beside(&self, blocks: &[PlacedBlock]) -> Option<Side> {
        if self.has_an_open_panel() {
            Some(Side::LowerEdge)
        } else if blocks.is_empty() {
            None
        } else {
            Some(Side::Top)
        }
    }

    pub(super) fn draw_the_scene(&mut self) {
        self.app.a_question_or_field_takes_the_keys = self.a_question_or_field_takes_the_keys();
        let are_the_terminals_covered = self.are_the_terminals_covered();
        self.app.are_the_terminals_covered = are_the_terminals_covered;
        let runtime = &self.configuration.runtime;
        self.laid_out.waits_for_the_trees &= runtime.draws() || runtime.wants_a_frame();
        self.app.holds_its_picture = self.laid_out.waits_for_the_trees
            || self.end_of_the_wait_for_the_first_rows().is_some()
            || self.quick_terminal_has_nothing_to_draw();
        let pointed = self.what_is_pointed_at();
        self.app.touched = pointed.as_ref().and_then(PointedAt::touched_in_the_app);
        if !self.app.takes_a_picture() {
            return;
        }
        let (Some(plan), Some(colors)) = (&self.laid_out.plan, self.app.colors()) else {
            return;
        };
        let layout = &self.laid_out.layout;
        let field = self.field_in_its_place();
        let color = colors.text.opaque();
        let look = self.what_looks_pointed_at(pointed.as_ref());
        let is_in_the_palette = pointed.as_ref().is_some_and(PointedAt::is_in_the_palette);
        let shapes_in = |level: Level| {
            let placed = layout.placed_in(|part| Level::of(part) == level);
            let look = if (level == Level::OverItsTexts) == is_in_the_palette {
                look
            } else {
                LooksPointedAt::Nothing
            };
            plan.shapes_with_a_field((&placed, field.as_ref()), (look, color))
        };
        let panels = if self.has_a_configuration {
            let mut panels = shapes_in(Level::OfTheWindow);
            panels.extend(self.line_of_the_drag(color));
            panels
        } else {
            Vec::new()
        };
        let mut over_the_window = shapes_in(Level::OverTheWindow);
        over_the_window.extend(self.line_around_the_reached_place(color));
        let read = plan.read_aloud(layout, (FIRST_NUMBER_OF_OTHER_ELEMENTS, self.shown));
        let question = self.placed_question();
        let touched = pointed.as_ref().and_then(PointedAt::touched_number);
        let panel = self.panel_touched_at(touched);
        let blocks = if self.app.shows_why_it_has_no_holder() {
            Vec::new()
        } else {
            self.placed_blocks_of_the_terminals()
        };
        self.app.side_of_every_notice = self.side_of_every_notice_beside(&blocks);
        let shapes_of = |blocks: &[PlacedBlock]| -> Vec<Shape> {
            let shapes = blocks.iter().map(|block| block.shapes(&colors, touched));
            shapes.flatten().collect()
        };
        let above_the_terminals: Vec<Shape> = over_the_window
            .into_iter()
            .chain(shapes_of(&blocks))
            .chain(shapes_in(Level::OverItsTexts))
            .chain(panel.iter().flat_map(|panel| panel.shapes(&colors)))
            .chain(shapes_of(question.as_slice()))
            .collect();
        let elements_of_the_panels: Vec<Element> = read
            .iter()
            .map(|read| read.element.clone())
            .chain(blocks.iter().flat_map(PlacedBlock::elements))
            .chain(panel.iter().flat_map(PlacedPanel::elements))
            .chain(question.iter().flat_map(PlacedBlock::elements))
            .collect();
        let terminals = self
            .terminals_in_the_window()
            .into_iter()
            .filter(|_| !are_the_terminals_covered)
            .map(|shown| self.terminal_to_draw(shown))
            .collect();
        let of_the_menus = read
            .iter()
            .filter_map(|read| Some((read.element.number, read.order_for_the_menu.clone()?)))
            .collect();
        let of_the_nodes = read
            .into_iter()
            .filter_map(|read| Some((read.element.number, ActOfAPress::Runs(read.order?))));
        let acts_of_the_elements = ActsOfPresses {
            computer: Some(self.link.chosen()),
            of_the_numbers: of_the_nodes
                .chain(panel.iter().flat_map(PlacedPanel::acts))
                .chain(self.acts_of_the_question())
                .collect(),
            of_the_menus,
        };
        self.app.scene = Scene {
            panels,
            elements_of_the_panels,
            acts_of_the_elements,
            terminals,
            above_the_terminals,
        };
    }
}
