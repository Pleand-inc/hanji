use hanji_configuration::layout::NodePlace;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::tree::{PlaceName, Tree, Trees};

use crate::appearances::APPEARANCES;
use crate::catalogue::{Catalogue, Standing};
use crate::components::fault::ComponentFault;
use crate::examples::BuiltExamples;
use crate::property::{Property, differences};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    First,
    FirstWithAClick,
    FirstWithoutAClick,
    Second,
    Third,
    Last,
    Each,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Drawn {
    example: &'static str,
    at: &'static [Step],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum LeftOut {
    Node(&'static [Step]),
    ChildrenFrom(usize, &'static [Step]),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Pair {
    entry: &'static str,
    slot: &'static str,
    component: &'static str,
    left_out_of_further_ones: &'static [LeftOut],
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

const PAIRS: [Pair; 18] = [
    Pair {
        entry: "C-1",
        slot: "mark",
        component: "C-2",
        left_out_of_further_ones: &[],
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
        left_out_of_further_ones: &[LeftOut::Node(&[Step::First])],
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 여럿",
            at: &[Step::First, Step::Second, Step::Each],
        },
        alone: Drawn {
            example: "목록의 줄/작업 중",
            at: &[],
        },
    },
    Pair {
        entry: "C-4",
        slot: "head",
        component: "C-10",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 없음",
            at: &[Step::First, Step::First, Step::First],
        },
        alone: Drawn {
            example: "목록의 단추/새 탭",
            at: &[],
        },
    },
    Pair {
        entry: "C-4",
        slot: "head",
        component: "C-11",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 없음",
            at: &[Step::First, Step::First, Step::Last],
        },
        alone: Drawn {
            example: "작은 단추/다른 폴더",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-4",
        slot: "foot",
        component: "C-10",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "에이전트 목록/탭 없음",
            at: &[Step::First, Step::Last, Step::First],
        },
        alone: Drawn {
            example: "목록의 단추/설정",
            at: &[],
        },
    },
    Pair {
        entry: "C-5",
        slot: "end",
        component: "C-3",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "탭 줄/탭 셋",
            at: &[Step::First, Step::Last],
        },
        alone: Drawn {
            example: "단추/새 탭",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-8",
        slot: "control",
        component: "C-7",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "설정의 줄/여럿 중 하나",
            at: &[Step::First, Step::Third, Step::First],
        },
        alone: Drawn {
            example: "고르는 칸/고른 것",
            at: &[Step::First, Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-8",
        slot: "control",
        component: "C-15",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "설정의 줄/켜고 끔",
            at: &[Step::First, Step::Third],
        },
        alone: Drawn {
            example: "스위치/켬",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-8",
        slot: "control",
        component: "C-16",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "설정의 줄/올리고 내림",
            at: &[Step::First, Step::Third],
        },
        alone: Drawn {
            example: "크기 조절/14",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-9",
        slot: "head",
        component: "C-11",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "설정 화면/고를 수 있음",
            at: &[Step::First, Step::First, Step::First, Step::Last],
        },
        alone: Drawn {
            example: "작은 단추/닫기",
            at: &[Step::First, Step::First],
        },
    },
    Pair {
        entry: "C-9",
        slot: "sample",
        component: "C-18",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "설정 화면/고를 수 있음",
            at: &[Step::First, Step::First, Step::Third, Step::Second],
        },
        alone: Drawn {
            example: "터미널 견본/빈 자리",
            at: &[],
        },
    },
    Pair {
        entry: "C-9",
        slot: "rows",
        component: "C-8",
        left_out_of_further_ones: &[
            LeftOut::ChildrenFrom(1, &[Step::Second]),
            LeftOut::ChildrenFrom(2, &[]),
        ],
        in_the_slot: Drawn {
            example: "설정 화면/고를 수 있음",
            at: &[
                Step::First,
                Step::First,
                Step::Each,
                Step::Last,
                Step::Each,
                Step::FirstWithoutAClick,
            ],
        },
        alone: Drawn {
            example: "설정의 줄/여럿 중 하나",
            at: &[Step::First],
        },
    },
    Pair {
        entry: "C-9",
        slot: "rows",
        component: "C-17",
        left_out_of_further_ones: &[LeftOut::ChildrenFrom(1, &[Step::Second])],
        in_the_slot: Drawn {
            example: "설정 화면/고를 수 있음",
            at: &[
                Step::First,
                Step::First,
                Step::Each,
                Step::Last,
                Step::Each,
                Step::FirstWithAClick,
            ],
        },
        alone: Drawn {
            example: "여는 줄/시작 폴더",
            at: &[Step::First],
        },
    },
    Pair {
        entry: "C-14",
        slot: "folders",
        component: "C-12",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "처음 화면/쓰던 폴더",
            at: &[
                Step::First,
                Step::Second,
                Step::Second,
                Step::First,
                Step::Each,
            ],
        },
        alone: Drawn {
            example: "폴더의 줄/고른 폴더",
            at: &[],
        },
    },
    Pair {
        entry: "C-14",
        slot: "other",
        component: "C-12",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "처음 화면/쓰던 폴더",
            at: &[Step::First, Step::Second, Step::Second, Step::Last],
        },
        alone: Drawn {
            example: "폴더의 줄/다른 폴더 고르기",
            at: &[],
        },
    },
    Pair {
        entry: "C-14",
        slot: "foot",
        component: "C-13",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "처음 화면/쓰던 폴더",
            at: &[Step::First, Step::Second, Step::Last],
        },
        alone: Drawn {
            example: "으뜸 단추/시작",
            at: &[Step::First],
        },
    },
    Pair {
        entry: "C-20",
        slot: "rows",
        component: "C-19",
        left_out_of_further_ones: &[],
        in_the_slot: Drawn {
            example: "명령 찾기/모든 명령",
            at: &[Step::Second, Step::Each],
        },
        alone: Drawn {
            example: "명령의 줄/고른 명령",
            at: &[Step::First],
        },
    },
    Pair {
        entry: "P-1",
        slot: "list",
        component: "C-4",
        left_out_of_further_ones: &[],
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

fn children_of(trees: &Trees, place: NodePlace) -> Vec<NodePlace> {
    let Some(tree) = trees.of(place.part) else {
        return Vec::new();
    };
    let numbers = tree.node(place.number).map(|node| node.children.iter());
    let numbers = numbers.into_iter().flatten().copied();
    numbers
        .filter_map(|number| {
            let part = tree.node(number)?.place().and_then(PlaceName::part);
            let root = part.map(|part| NodePlace {
                part,
                number: Tree::ROOT,
            });
            Some(root.unwrap_or(NodePlace { number, ..place }))
        })
        .collect()
}

fn takes_a_click(trees: &Trees, place: NodePlace) -> bool {
    let node = trees
        .of(place.part)
        .and_then(|tree| tree.node(place.number));
    node.is_some_and(|node| node.on_click.is_some())
}

fn nodes_after(trees: &Trees, place: NodePlace, step: Step) -> Vec<NodePlace> {
    let children = children_of(trees, place);
    let first = children.first().copied();
    let one = match step {
        Step::First => first,
        Step::FirstWithAClick => first.filter(|first| takes_a_click(trees, *first)),
        Step::FirstWithoutAClick => first.filter(|first| !takes_a_click(trees, *first)),
        Step::Second => children.get(1).copied(),
        Step::Third => children.get(2).copied(),
        Step::Last => children.last().copied(),
        Step::Each => return children,
    };
    one.into_iter().collect()
}

fn nodes_from(trees: &Trees, place: NodePlace, steps: &[Step]) -> Vec<NodePlace> {
    steps.iter().fold(vec![place], |places, step| {
        let places = places.into_iter();
        places
            .flat_map(|place| nodes_after(trees, place, *step))
            .collect()
    })
}

fn nodes_at(trees: &Trees, steps: &[Step]) -> Vec<NodePlace> {
    let root = NodePlace {
        part: PartName::Window,
        number: Tree::ROOT,
    };
    nodes_from(trees, root, steps)
}

fn each_size_below(tree: &Tree, number: usize) -> Vec<(usize, Property)> {
    let numbers = tree.with_all_below(number).into_iter();
    numbers
        .flat_map(|number| SIZES.map(|size| (number, size)))
        .collect()
}

impl LeftOut {
    fn sizes_in(self, tree: &Tree, node: usize) -> Vec<(usize, Property)> {
        match self {
            Self::Node(_) => each_size_below(tree, node),
            Self::ChildrenFrom(kept, _) => {
                let children = tree.node(node).map(|node| node.children.iter().skip(kept));
                let children = children.into_iter().flatten();
                children
                    .flat_map(|child| each_size_below(tree, *child))
                    .chain([(node, Property::Children)])
                    .collect()
            }
        }
    }

    fn sizes_below(self, trees: &Trees, component: NodePlace) -> Vec<(usize, Property)> {
        let steps = match self {
            Self::Node(steps) | Self::ChildrenFrom(_, steps) => steps,
        };
        let nodes = nodes_from(trees, component, steps).into_iter();
        nodes
            .filter_map(|node| Some(self.sizes_in(trees.of(node.part)?, node.number)))
            .flatten()
            .collect()
    }
}

fn drawn_in(
    examples: &BuiltExamples,
    drawn: Drawn,
    appearance: Appearance,
) -> Option<(&Tree, usize)> {
    let trees = &examples.named(drawn.example, appearance)?.plan.trees;
    let place = nodes_at(trees, drawn.at).into_iter().next()?;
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
        let trees = &examples.named(example, appearance)?.plan.trees;
        let ones = nodes_at(trees, at);
        let (first, further) = ones.split_first()?;
        let tree = trees.of(first.part)?;
        let left_out = self.left_out_of_further_ones.iter();
        let left_out: Vec<(usize, Property)> = left_out
            .flat_map(|left_out| left_out.sizes_below(trees, *first))
            .collect();
        let mut found = further
            .iter()
            .flat_map(|one| differences([(tree, first.number), (tree, one.number)]));
        let (_, property) =
            found.find(|found| SIZES.contains(&found.1) && !left_out.contains(found))?;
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
