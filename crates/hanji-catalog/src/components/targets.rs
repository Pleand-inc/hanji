use hanji_configuration::layout::{Placed, Scrolls};
use hanji_configuration::pipe::shape::Size;
use hanji_configuration::tree::{Node, NodeKind, Tree};

use crate::components::fault::ComponentFault;
use crate::examples::{Built, BuiltExamples};
use crate::property::Property;

const LEAST_SIDE: f32 = 24.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Target {
    pub example: String,
    pub command: String,
    pub size: Size,
    pub has_a_name: bool,
    pub missing_backgrounds: Vec<Property>,
}

fn holds_a_letter(text: &str) -> bool {
    text.contains(char::is_alphabetic)
}

fn shows_a_letter(node: &Node) -> bool {
    match &node.kind {
        NodeKind::Text(text) => holds_a_letter(&text.text),
        NodeKind::Row
        | NodeKind::Column
        | NodeKind::Scroll
        | NodeKind::TurningSign { .. }
        | NodeKind::Place(_) => false,
    }
}

fn has_a_name(tree: &Tree, number: usize) -> bool {
    if let Some(label) = tree.node(number).and_then(|node| node.label.as_deref()) {
        return holds_a_letter(label);
    }
    let inside = tree.with_all_below(number).into_iter();
    let mut inside = inside.filter_map(|number| tree.node(number));
    inside.any(shows_a_letter)
}

fn missing_backgrounds_of(node: &Node) -> Vec<Property> {
    let backgrounds = [
        (Property::HoverBackground, node.style.hover_background),
        (Property::PressedBackground, node.style.pressed_background),
    ];
    let missing = backgrounds.into_iter().filter(|(_, held)| held.is_none());
    missing.map(|(property, _)| property).collect()
}

fn target_at(built: &Built, placed: &Placed) -> Option<Target> {
    let tree = built.plan.tree(placed.node.part)?;
    let node = tree.node(placed.node.number)?;
    let order = node.on_click.as_ref()?;
    Some(Target {
        example: built.name.clone(),
        command: order.command.clone(),
        size: Size {
            width: placed.area.width,
            height: placed.area.height,
        },
        has_a_name: has_a_name(tree, placed.node.number),
        missing_backgrounds: missing_backgrounds_of(node),
    })
}

#[must_use]
pub fn targets_in(examples: &BuiltExamples) -> Vec<Target> {
    let mut targets = Vec::new();
    for built in &examples.all {
        let layout = built.plan.layout(&Scrolls::default());
        let placed = layout.placed.iter();
        targets.extend(placed.filter_map(|placed| target_at(built, placed)));
    }
    targets
}

fn each_once(faults: impl Iterator<Item = ComponentFault>) -> Vec<ComponentFault> {
    let mut once = Vec::new();
    for fault in faults {
        if !once.contains(&fault) {
            once.push(fault);
        }
    }
    once
}

#[must_use]
pub fn faults_in_the_sizes(examples: &BuiltExamples) -> Vec<ComponentFault> {
    let targets = targets_in(examples).into_iter();
    let small = targets.filter(|target| target.size.width.min(target.size.height) < LEAST_SIDE);
    each_once(small.map(|target| ComponentFault::TargetTooSmall {
        example: target.example,
        command: target.command,
        size: target.size,
    }))
}

#[must_use]
pub fn faults_in_the_names(examples: &BuiltExamples) -> Vec<ComponentFault> {
    let targets = targets_in(examples).into_iter();
    let nameless = targets.filter(|target| !target.has_a_name);
    each_once(nameless.map(|target| ComponentFault::TargetWithoutAName {
        example: target.example,
        command: target.command,
    }))
}

#[must_use]
pub fn faults_in_the_backgrounds(examples: &BuiltExamples) -> Vec<ComponentFault> {
    let targets = targets_in(examples).into_iter();
    each_once(targets.flat_map(|target| {
        let missing = target.missing_backgrounds.into_iter();
        missing.map(move |property| ComponentFault::TargetWithoutABackground {
            example: target.example.clone(),
            command: target.command.clone(),
            property,
        })
    }))
}
