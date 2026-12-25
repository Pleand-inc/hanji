use hanji_app::configuration::layout::{Placed, Scrolls};
use hanji_app::configuration::tree::{Node, NodeKind, Tree};
use hanji_app::pipe::shape::Size;

use crate::components::fault::ComponentFault;
use crate::examples::{Built, BuiltExamples};

const LEAST_SIDE: f32 = 24.0;

#[derive(Clone, PartialEq, Debug)]
pub struct Target {
    pub example: String,
    pub command: String,
    pub size: Size,
    pub has_a_name: bool,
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

fn target_at(built: &Built, placed: &Placed) -> Option<Target> {
    let tree = built.plan.tree(placed.node.part)?;
    let order = tree.node(placed.node.number)?.on_click.as_ref()?;
    Some(Target {
        example: built.name.clone(),
        command: order.command.clone(),
        size: Size {
            width: placed.area.width,
            height: placed.area.height,
        },
        has_a_name: has_a_name(tree, placed.node.number),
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
