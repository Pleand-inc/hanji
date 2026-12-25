use hanji_app::configuration::layout::NodePlace;
use hanji_app::configuration::names::PartName;
use hanji_app::configuration::tree::{PlaceName, Tree, Trees};
use hanji_app::pipe::told::Appearance;

use crate::appearances::APPEARANCES;
use crate::catalogue::{Catalogue, Standing};
use crate::components::fault::ComponentFault;
use crate::examples::BuiltExamples;
use crate::property::{Property, differences};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    First,
    Last,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Drawn {
    example: &'static str,
    at: &'static [Step],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Pair {
    entry: &'static str,
    slot: &'static str,
    component: &'static str,
    is_repeated: bool,
    in_the_slot: Drawn,
    alone: Drawn,
}

const SIZES: [Property; 7] = [
    Property::Size,
    Property::Width,
    Property::Height,
    Property::Padding,
    Property::Gap,
    Property::Radius,
    Property::Children,
];

const BUTTON_ALONE: Drawn = Drawn {
    example: "단추/새 탭",
    at: &[Step::First, Step::First],
};

const PAIRS: [Pair; 5] = [
    Pair {
        entry: "C-1",
        slot: "mark",
        component: "C-2",
        is_repeated: false,
        in_the_slot: Drawn {
            example: "목록의 줄/오류",
            at: &[Step::First],
        },
        alone: Drawn {
            example: "상태의 표시/오류",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-4",
        slot: "rows",
        component: "C-1",
        is_repeated: true,
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 여럿",
            at: &[Step::First, Step::First, Step::First],
        },
        alone: Drawn {
            example: "목록의 줄/작업 중",
            at: &[],
        },
    },
    Pair {
        entry: "C-4",
        slot: "foot",
        component: "C-3",
        is_repeated: false,
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 없음",
            at: &[Step::First, Step::Last, Step::First],
        },
        alone: BUTTON_ALONE,
    },
    Pair {
        entry: "C-5",
        slot: "end",
        component: "C-3",
        is_repeated: false,
        in_the_slot: Drawn {
            example: "탭 줄/탭 셋",
            at: &[Step::First, Step::Last],
        },
        alone: BUTTON_ALONE,
    },
    Pair {
        entry: "P-1",
        slot: "list",
        component: "C-4",
        is_repeated: false,
        in_the_slot: Drawn {
            example: "창/탭 여럿",
            at: &[Step::First],
        },
        alone: Drawn {
            example: "에이전트 목록/탭 여럿",
            at: &[Step::First],
        },
    },
];

fn node_after(trees: &Trees, place: NodePlace, step: Step) -> Option<NodePlace> {
    let children = &trees.of(place.part)?.node(place.number)?.children;
    let child = match step {
        Step::First => children.first(),
        Step::Last => children.last(),
    };
    let number = *child?;
    let node = trees.of(place.part)?.node(number)?;
    let part = node.place().and_then(PlaceName::part);
    let root = part.map(|part| NodePlace {
        part,
        number: Tree::ROOT,
    });
    Some(root.unwrap_or(NodePlace { number, ..place }))
}

fn node_at(trees: &Trees, steps: &[Step]) -> Option<NodePlace> {
    let root = NodePlace {
        part: PartName::Window,
        number: Tree::ROOT,
    };
    let mut steps = steps.iter();
    steps.try_fold(root, |place, step| node_after(trees, place, *step))
}

fn drawn_in(
    examples: &BuiltExamples,
    drawn: Drawn,
    appearance: Appearance,
) -> Option<(&Tree, usize)> {
    let trees = &examples.named(drawn.example, appearance)?.plan.trees;
    let place = node_at(trees, drawn.at)?;
    Some((trees.of(place.part)?, place.number))
}

impl Pair {
    fn difference_in(
        self,
        examples: &BuiltExamples,
        appearance: Appearance,
    ) -> Option<ComponentFault> {
        let both = [self.in_the_slot, self.alone];
        let fault = |property: Option<Property>| ComponentFault::AnotherInTheSlot {
            examples: both.map(|drawn| drawn.example.to_owned()),
            appearance,
            property,
        };
        let drawn = both.map(|drawn| drawn_in(examples, drawn, appearance));
        let [Some(in_the_slot), Some(alone)] = drawn else {
            return Some(fault(None));
        };
        let found = differences([in_the_slot, alone]);
        let (_, property) = found.first()?;
        Some(fault(Some(*property)))
    }

    fn difference_in_a_further_one(
        self,
        examples: &BuiltExamples,
        appearance: Appearance,
    ) -> Option<ComponentFault> {
        let Drawn { example, at } = self.in_the_slot;
        let (_, above) = at.split_last().filter(|_| self.is_repeated)?;
        let trees = &examples.named(example, appearance)?.plan.trees;
        let around = node_at(trees, above)?;
        let tree = trees.of(around.part)?;
        let (first, further) = tree.node(around.number)?.children.split_first()?;
        let mut found = further
            .iter()
            .flat_map(|one| differences([(tree, *first), (tree, *one)]));
        let (_, property) = found.find(|(_, property)| SIZES.contains(property))?;
        Some(ComponentFault::FurtherOneOfAnotherSize {
            example: example.to_owned(),
            appearance,
            property,
        })
    }

    fn faults_in(self, examples: &BuiltExamples) -> Vec<ComponentFault> {
        let mut faults = Vec::new();
        for appearance in APPEARANCES {
            faults.extend(self.difference_in(examples, appearance));
            faults.extend(self.difference_in_a_further_one(examples, appearance));
        }
        faults
    }
}

#[must_use]
pub fn faults_of(catalogue: &Catalogue, examples: &BuiltExamples) -> Vec<ComponentFault> {
    let mut faults = Vec::new();
    for (entry, piece) in catalogue.pieces() {
        if piece.head.standing.value() != Some(&Standing::Ready) {
            continue;
        }
        for slot in piece.slots() {
            for component in slot.holds.items() {
                let pair = PAIRS.into_iter().find(|pair| {
                    entry.number.as_deref() == Some(pair.entry)
                        && pair.slot == slot.told()
                        && pair.component == component
                });
                match pair {
                    Some(pair) => faults.extend(pair.faults_in(examples)),
                    None => faults.push(ComponentFault::SlotWithoutAPair {
                        entry: entry.clone(),
                        slot: slot.told().to_owned(),
                    }),
                }
            }
        }
    }
    faults
}
