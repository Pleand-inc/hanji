use hanji_app::configuration::layout::NodePlace;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::tree::{Node, Tree};

use crate::examples::Built;
use crate::property::{Property, size_of};
use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::probe::Probe;

const PROPERTIES_OF_EACH_TEXT_AND_SIGN: [Property; 2] = [Property::Size, Property::Color];

fn look_of(node: &Node) -> Vec<Property> {
    let without_a_look = Node::of(node.kind.clone());
    let is_a_text_or_a_sign = size_of(node).is_some();
    let properties = Kind::ALL.into_iter().flat_map(Kind::properties).copied();
    properties
        .filter(|property| {
            property.is_another_in([node, &without_a_look])
                || is_a_text_or_a_sign && PROPERTIES_OF_EACH_TEXT_AND_SIGN.contains(property)
        })
        .collect()
}

fn look_in(built: &Built) -> Vec<(NodePlace, Property)> {
    let mut look = Vec::new();
    for part in PartName::ALL {
        let Some(tree) = built.plan.trees.of(part) else {
            continue;
        };
        for number in tree.with_all_below(Tree::ROOT) {
            let properties = tree.node(number).map_or_default(look_of).into_iter();
            look.extend(properties.map(|property| (NodePlace { part, number }, property)));
        }
    }
    look
}

impl Probe {
    fn changed_in(&self, built: &Built) -> Vec<(NodePlace, Property)> {
        let changes = self.all.iter().flat_map(|probed| &probed.changes);
        changes
            .filter(|change| change.appearance == built.appearance && change.example == built.name)
            .map(|change| (change.node, change.property))
            .collect()
    }

    pub(crate) fn values_of_no_token(&self) -> Vec<TokenFault> {
        let mut faults = Vec::new();
        for built in &self.examples.all {
            let changed = self.changed_in(built);
            let look = look_in(built).into_iter();
            for (_, property) in look.filter(|value| !changed.contains(value)) {
                let fault = TokenFault::FromNoToken {
                    example: built.name.clone(),
                    appearance: built.appearance,
                    property,
                };
                if !faults.contains(&fault) {
                    faults.push(fault);
                }
            }
        }
        faults
    }
}
