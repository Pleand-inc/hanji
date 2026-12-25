use crate::configuration::definitions::Order;
use crate::configuration::layout::{Layout, NodePlace, Plan};
use crate::configuration::tree::Tree;
use crate::pipe::told::{Button, Mouse, MousePhase};

#[derive(Clone, PartialEq, Debug)]
struct Target {
    place: NodePlace,
    tree: Tree,
    on_click: Order,
    on_double_click: Option<Order>,
    pressed_at: u64,
}

impl Target {
    fn under(mouse: Mouse, (plan, layout): (&Plan, &Layout)) -> Option<Self> {
        let place = plan.takes_the_click_at(layout, mouse.point)?.node;
        let node = plan.node(place)?;
        Some(Self {
            place,
            tree: plan.tree(place.part)?.clone(),
            on_click: node.on_click.clone()?,
            on_double_click: node.on_double_click.clone(),
            pressed_at: mouse.milliseconds,
        })
    }

    fn is_where(&self, other: &Self) -> bool {
        self.place == other.place
            || (self.place.part == other.place.part && self.tree != other.tree)
    }

    fn is_double_after(&self, first: &Self, longest: u32) -> bool {
        let passed = self.pressed_at.saturating_sub(first.pressed_at);
        self.on_double_click.is_some()
            && self.on_double_click == first.on_double_click
            && self.is_where(first)
            && passed <= u64::from(longest)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Clicks {
    pressed: Option<Target>,
    clicked_once: Option<Target>,
}

impl Clicks {
    pub fn give_way_to_a_drag(&mut self) {
        *self = Self::default();
    }

    pub fn take(
        &mut self,
        (mouse, longest): (Mouse, u32),
        shown: (&Plan, &Layout),
    ) -> Option<Order> {
        match mouse.phase {
            MousePhase::Press => {
                self.pressed = if mouse.is_of_the_left_button_without_control() {
                    Target::under(mouse, shown)
                } else {
                    None
                };
                if self.pressed.is_none() {
                    self.clicked_once = None;
                }
                None
            }
            MousePhase::Release if mouse.button == Button::Left => {
                let pressed = self.pressed.take()?;
                let first = self.clicked_once.take();
                let under = Target::under(mouse, shown)?;
                if !under.is_where(&pressed) || under.on_click != pressed.on_click {
                    return None;
                }
                if first.is_some_and(|first| pressed.is_double_after(&first, longest)) {
                    return under.on_double_click;
                }
                let order = under.on_click;
                self.clicked_once = Some(pressed);
                Some(order)
            }
            MousePhase::Release
            | MousePhase::Drag
            | MousePhase::Motion
            | MousePhase::PressThatActivates => None,
        }
    }
}
