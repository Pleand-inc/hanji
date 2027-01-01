use hanji_configuration::drawn_shape::Shape;
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::terminal::colors::Colors;

use crate::accessibility::ActOfAPress;
use crate::others::panel::NUMBER_OF_THE_LIST;
use crate::others::press::Press;
use crate::own_look::OwnLook;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct PlacedPress {
    pub(super) area: Area,
    pub(super) number: u32,
    pub(super) press: Press,
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlacedPanel {
    whole: Area,
    pub(super) inside: Area,
    pub(super) shapes: Vec<Shape>,
    pub(super) elements: Vec<Element>,
    pub(super) presses: Vec<PlacedPress>,
    pub(super) field: Option<Area>,
    height_of_the_parts: f32,
}

impl PlacedPanel {
    pub(super) const fn empty((whole, inside): (Area, Area)) -> Self {
        Self {
            whole,
            inside,
            shapes: Vec::new(),
            elements: Vec::new(),
            presses: Vec::new(),
            field: None,
            height_of_the_parts: 0.0,
        }
    }

    pub(super) fn that_ends_at(self, end: f32) -> Self {
        let height_of_the_parts = end - self.whole.y;
        Self {
            whole: Area {
                height: self.whole.height.min(height_of_the_parts),
                ..self.whole
            },
            height_of_the_parts,
            ..self
        }
    }

    #[must_use]
    pub fn furthest_scroll(&self) -> f32 {
        (self.height_of_the_parts - self.whole.height).max(0.0)
    }

    #[must_use]
    pub fn holds(&self, point: Point) -> bool {
        self.whole.holds(point)
    }

    #[must_use]
    pub fn number_at(&self, point: Point) -> Option<u32> {
        self.presses
            .iter()
            .find(|placed| self.whole.holds(point) && placed.area.holds(point))
            .map(|placed| placed.number)
    }

    #[must_use]
    pub fn has_a_field_at(&self, point: Point) -> bool {
        self.holds(point) && self.field.is_some_and(|area| area.holds(point))
    }

    #[must_use]
    pub fn press_of(&self, number: u32) -> Option<Press> {
        self.presses
            .iter()
            .find(|placed| placed.number == number)
            .map(|placed| placed.press)
    }

    #[must_use]
    pub fn offers(&self, press: Press) -> bool {
        self.presses.iter().any(|placed| placed.press == press)
    }

    pub fn acts(&self) -> impl Iterator<Item = (u32, ActOfAPress)> {
        let presses = self.presses.iter();
        presses.map(|placed| (placed.number, ActOfAPress::InThePanel(placed.press)))
    }

    #[must_use]
    pub fn shapes(&self, colors: &Colors) -> Vec<Shape> {
        let mut shapes = OwnLook::of(colors).sheet(self.whole);
        shapes.push(Shape::Group {
            area: self.whole,
            shapes: self.shapes.clone(),
        });
        shapes
    }

    #[must_use]
    pub fn elements(&self) -> Vec<Element> {
        let list = Element {
            number: NUMBER_OF_THE_LIST,
            list: None,
            area: self.whole,
            label: String::new(),
            has_a_menu: false,
            kind: ElementKind::List,
        };
        let is_seen = |element: &&Element| {
            element.area.y + element.area.height > self.whole.y
                && element.area.y < self.whole.y + self.whole.height
        };
        let seen = self.elements.iter().filter(is_seen).cloned();
        [list].into_iter().chain(seen).collect()
    }
}
