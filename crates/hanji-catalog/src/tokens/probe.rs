use hanji_configuration::layout::NodePlace;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Tree, Trees};

use crate::examples::{BuiltExamples, NotBuilt};
use crate::property::{Property, differences};
use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::written::{WrittenToken, WrittenTokens, WrittenValue};

const NUMBER_WHERE_NONE_IS_WRITTEN: &str = "7";
const HALF: f32 = 50.0;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Change {
    pub example: String,
    pub appearance: Appearance,
    pub node: NodePlace,
    pub property: Property,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Probed {
    pub token: String,
    pub changes: Vec<Change>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Probe {
    pub examples: BuiltExamples,
    pub all: Vec<Probed>,
}

fn differences_of([one, other]: [&Trees; 2]) -> Vec<(NodePlace, Property)> {
    let mut found = Vec::new();
    for part in PartName::ALL {
        let (Some(tree), Some(tree_in_the_other)) = (one.of(part), other.of(part)) else {
            continue;
        };
        let roots = [(tree, Tree::ROOT), (tree_in_the_other, Tree::ROOT)];
        let changed = differences(roots).into_iter();
        found.extend(changed.map(|(number, property)| (NodePlace { part, number }, property)));
    }
    found
}

#[must_use]
pub fn changes_between(before: &BuiltExamples, after: &BuiltExamples) -> Vec<Change> {
    let mut changes = Vec::new();
    for (built, changed) in before.all.iter().zip(&after.all) {
        let found = differences_of([&built.plan.trees, &changed.plan.trees]).into_iter();
        changes.extend(found.map(|(node, property)| Change {
            example: built.name.clone(),
            appearance: built.appearance,
            node,
            property,
        }));
    }
    changes
}

fn written_color(color: Color) -> String {
    let Color {
        red,
        green,
        blue,
        alpha,
    } = color;
    format!("\"#{red:02x}{green:02x}{blue:02x}{alpha:02x}\"")
}

fn another_value(token: &WrittenToken) -> String {
    match token.value {
        Some(WrittenValue::Color(color)) => written_color(Color {
            red: u8::MAX - color.red,
            green: u8::MAX - color.green,
            blue: u8::MAX - color.blue,
            alpha: color.alpha,
        }),
        Some(WrittenValue::Number(number)) => (number + 1.0).to_string(),
        Some(WrittenValue::Percent(percent)) => {
            let step = if percent > HALF { -1.0 } else { 1.0 };
            format!("'(percent {})", percent + step)
        }
        None => NUMBER_WHERE_NONE_IS_WRITTEN.to_owned(),
    }
}

impl Probe {
    pub fn of(shipped: &Shipped) -> Result<Self, NotBuilt> {
        let written = WrittenTokens::of(shipped)?;
        let examples = BuiltExamples::of(shipped)?;
        let tokens = written.names().into_iter();
        let all = tokens.map(|token| Probed::of(token, (shipped, &written), &examples));
        let all = all.collect::<Result<_, _>>()?;
        Ok(Self { examples, all })
    }

    #[must_use]
    pub fn faults(&self) -> Vec<TokenFault> {
        let of_the_tokens = self.all.iter().flat_map(Probed::faults);
        of_the_tokens.chain(self.values_of_no_token()).collect()
    }
}

impl Probed {
    pub fn of(
        token: String,
        (shipped, written): (&Shipped, &WrittenTokens),
        before: &BuiltExamples,
    ) -> Result<Self, NotBuilt> {
        let with_another_value = written.put_into(shipped, |held| {
            (held.name == token).then(|| another_value(held))
        });
        let after = BuiltExamples::of(&with_another_value)?;
        let changes = changes_between(before, &after);
        Ok(Self { token, changes })
    }

    #[must_use]
    pub fn faults(&self) -> Vec<TokenFault> {
        if self.changes.is_empty() {
            return vec![TokenFault::ChangesNothing(self.token.clone())];
        }
        let own = Kind::of(&self.token).map_or_default(Kind::properties);
        let mut faults = Vec::new();
        for change in &self.changes {
            let fault = TokenFault::ChangesAnotherKind {
                token: self.token.clone(),
                example: change.example.clone(),
                appearance: change.appearance,
                property: change.property,
            };
            if !own.contains(&change.property) && !faults.contains(&fault) {
                faults.push(fault);
            }
        }
        faults
    }
}
