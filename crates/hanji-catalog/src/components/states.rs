use hanji_app::configuration::layout::Scrolls;
use hanji_app::configuration::tree::NodeKind;
use hanji_app::pipe::shape::Area;

use crate::appearances::APPEARANCES;
use crate::catalogue::Catalogue;
use crate::components::fault::ComponentFault;
use crate::examples::{Built, BuiltExamples};

#[derive(Clone, PartialEq, Eq, Debug)]
enum Shown {
    Box,
    Text { text: String, is_bold: bool },
    TurningSign,
}

fn shown_by(kind: &NodeKind) -> Shown {
    match kind {
        NodeKind::Text(text) => Shown::Text {
            text: text.text.clone(),
            is_bold: text.is_bold,
        },
        NodeKind::TurningSign { .. } => Shown::TurningSign,
        NodeKind::Row | NodeKind::Column | NodeKind::Scroll | NodeKind::Place(_) => Shown::Box,
    }
}

fn shown_without_colors(built: &Built) -> Vec<(Area, Shown)> {
    let placed = built.plan.layout(&Scrolls::default()).placed.into_iter();
    placed
        .filter_map(|placed| {
            let node = built.plan.node(placed.node)?;
            Some((placed.area, shown_by(&node.kind)))
        })
        .collect()
}

#[must_use]
pub fn faults_of(catalogue: &Catalogue, examples: &BuiltExamples) -> Vec<ComponentFault> {
    let mut faults = Vec::new();
    for (_, piece) in catalogue.pieces() {
        let names = piece.names_of_examples();
        for appearance in APPEARANCES {
            let shown = names.iter().filter_map(|name| {
                let built = examples.named(name, appearance)?;
                Some((name, shown_without_colors(built)))
            });
            let mut before: Vec<(&String, Vec<(Area, Shown)>)> = Vec::new();
            for (name, shown) in shown {
                let same = before.iter().filter(|(_, held)| *held == shown);
                faults.extend(same.map(|(first, _)| ComponentFault::ToldByColorsAlone {
                    examples: [(*first).clone(), name.clone()],
                    appearance,
                }));
                before.push((name, shown));
            }
        }
    }
    faults
}
