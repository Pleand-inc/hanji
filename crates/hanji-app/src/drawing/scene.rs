use hanji_configuration::description::CursorOptions;
use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::picture::Picture;
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::terminal::colors::Colors;

use crate::accessibility::ActsOfPresses;
use crate::drawing::grid::Grid;
use crate::drawing::sample::{blinks_in_the_sample, items_of_the_sample};
use crate::drawing::terminal::ShownTerminal;
use crate::motion::Step;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Situation {
    pub size: Size,
    pub grid: Grid,
    pub font_size: f32,
    pub colors: Colors,
    pub opacity: f32,
    pub bold_is_bright: bool,
    pub cursor: CursorOptions,
    pub is_active: bool,
    pub a_question_or_field_takes_the_keys: bool,
    pub step: Step,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Movement {
    pub has_a_turning_sign: bool,
    pub has_a_blinking_cursor: bool,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Scene {
    pub panels: Vec<Shape>,
    pub elements_of_the_panels: Vec<Element>,
    pub acts_of_the_elements: ActsOfPresses,
    pub terminals: Vec<ShownTerminal>,
    pub above_the_terminals: Vec<Shape>,
}

impl Scene {
    #[must_use]
    pub fn movement(&self, situation: &Situation) -> Movement {
        Movement {
            has_a_turning_sign: self.panels.iter().any(Shape::is_moving),
            has_a_blinking_cursor: self
                .terminals
                .iter()
                .any(|terminal| terminal.has_a_blinking_cursor(situation))
                || self.has_a_sample_that_blinks(situation),
        }
    }

    #[must_use]
    pub fn has_a_sample_that_blinks(&self, situation: &Situation) -> bool {
        self.above_the_terminals.iter().any(Shape::holds_a_sample)
            && blinks_in_the_sample(situation)
    }

    #[must_use]
    pub fn picture(&self, situation: &Situation, over_everything: &[Shape]) -> Picture {
        let items_of = |shape: &Shape| {
            shape.items(situation.step.of_the_signs, &|place| {
                items_of_the_sample(place, situation)
            })
        };
        let panels = self.panels.iter().flat_map(items_of);
        let terminals = self
            .terminals
            .iter()
            .flat_map(|terminal| terminal.items(situation));
        let above = self
            .above_the_terminals
            .iter()
            .chain(over_everything)
            .flat_map(items_of);
        Picture {
            size: situation.size,
            base: situation
                .colors
                .background
                .with_an_opacity_of(situation.opacity),
            items: panels.chain(terminals).chain(above).collect(),
        }
    }
}
