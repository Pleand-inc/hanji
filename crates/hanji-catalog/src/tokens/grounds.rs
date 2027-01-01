use hanji_configuration::layout::NodePlace;
use hanji_configuration::names::PartName;
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::shipped::Shipped;
use hanji_configuration::tree::{Node, PlaceName, Tree, Trees};

use crate::catalogue::Catalogue;
use crate::examples::{Built, BuiltExamples, NotBuilt};
use crate::property::color_of;
use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::written::WrittenTokens;

const BACKGROUND_WITHOUT_ONE_AROUND: &str = "color-background-panel";
const STEP_BETWEEN_TWO_COLORS: u32 = 0x01_02_03;

#[derive(Clone, PartialEq, Debug, Default)]
struct Ground {
    at_rest: Option<Color>,
    under_the_pointer_or_pressed: Vec<Color>,
}

#[derive(Clone, PartialEq, Debug)]
struct ColoredText {
    color: Color,
    ground: Ground,
}

impl Ground {
    fn inside(&self, node: &Node) -> Self {
        let around = self.under_the_pointer_or_pressed.iter().copied();
        let own = [node.style.hover_background, node.style.pressed_background];
        Self {
            at_rest: node.style.background.or(self.at_rest),
            under_the_pointer_or_pressed: around.chain(own.into_iter().flatten()).collect(),
        }
    }
}

fn texts_in(trees: &Trees) -> Vec<ColoredText> {
    let root_of = |part: PartName| NodePlace {
        part,
        number: Tree::ROOT,
    };
    let mut texts = Vec::new();
    let mut left = vec![(root_of(PartName::Window), Ground::default())];
    while let Some((place, around)) = left.pop() {
        let tree = trees.of(place.part);
        let Some(node) = tree.and_then(|tree| tree.node(place.number)) else {
            continue;
        };
        let ground = around.inside(node);
        let part = node.place().and_then(PlaceName::part).map(root_of);
        let children = node.children.iter();
        let children = children.map(|number| NodePlace {
            number: *number,
            ..place
        });
        left.extend(
            part.into_iter()
                .chain(children)
                .map(|child| (child, ground.clone())),
        );
        texts.extend(color_of(node).map(|color| ColoredText { color, ground }));
    }
    texts
}

struct Colors {
    of_the_tokens: Vec<(Color, String)>,
}

fn color_of_its_own(place: u32) -> Color {
    let [_, red, green, blue] = (place * STEP_BETWEEN_TWO_COLORS).to_be_bytes();
    Color {
        red,
        green,
        blue,
        alpha: u8::MAX,
    }
}

impl Colors {
    fn of(written: &WrittenTokens) -> Self {
        let colors = written.names().into_iter().filter(|name| {
            let mut all = written.all.iter();
            all.any(|token| token.name == *name && token.table.holds_colors())
        });
        let of_the_tokens = (1..).zip(colors);
        Self {
            of_the_tokens: of_the_tokens
                .map(|(place, name)| (color_of_its_own(place), name))
                .collect(),
        }
    }

    fn written_for(&self, name: &str) -> Option<String> {
        let mut held = self.of_the_tokens.iter();
        let (color, _) = held.find(|(_, token)| token == name)?;
        let Color {
            red, green, blue, ..
        } = color;
        Some(format!("\"#{red:02x}{green:02x}{blue:02x}\""))
    }

    fn token_with(&self, color: Color) -> Option<&str> {
        let mut held = self.of_the_tokens.iter();
        let (_, token) = held.find(|(held, _)| *held == color)?;
        Some(token)
    }

    fn backgrounds_of(&self, ground: &Ground) -> Vec<Option<&str>> {
        let at_rest = match ground.at_rest {
            Some(color) => self.token_with(color),
            None => Some(BACKGROUND_WITHOUT_ONE_AROUND),
        };
        let others = ground.under_the_pointer_or_pressed.iter();
        let others = others.map(|color| self.token_with(*color));
        [at_rest].into_iter().chain(others).collect()
    }
}

impl Catalogue {
    pub(crate) fn backgrounds_named_by(&self, token: &str) -> &[String] {
        let mut tokens = self.tokens.iter();
        let entry = tokens.find(|entry| entry.name.value().is_some_and(|name| name == token));
        entry.map_or_default(|entry| entry.stands_on.items())
    }

    fn faults_in_what_is_named(&self, tokens: &[String]) -> Vec<TokenFault> {
        let mut faults = Vec::new();
        for token in tokens.iter().filter(|name| is_a(Kind::TextColor, name)) {
            let named = self.backgrounds_named_by(token);
            if named.is_empty() {
                faults.push(TokenFault::StandsOnNothing(token.clone()));
            }
            let others = named.iter();
            let others =
                others.filter(|name| !is_a(Kind::BackgroundColor, name) || !tokens.contains(name));
            faults.extend(others.map(|named| TokenFault::StandsOnNoBackground {
                token: token.clone(),
                named: named.clone(),
            }));
        }
        faults
    }

    fn faults_in_the_example(&self, built: &Built, colors: &Colors) -> Vec<TokenFault> {
        let mut faults = Vec::new();
        for text in texts_in(&built.plan.trees) {
            let token = colors.token_with(text.color);
            let Some(token) = token.filter(|token| is_a(Kind::TextColor, token)) else {
                continue;
            };
            let named = self.backgrounds_named_by(token);
            for background in colors.backgrounds_of(&text.ground) {
                let is_named = named.iter().any(|named| Some(named.as_str()) == background);
                let fault = TokenFault::StandsElsewhere {
                    token: token.to_owned(),
                    example: built.name.clone(),
                    appearance: built.appearance,
                    background: background.map(str::to_owned),
                };
                if !is_named && !faults.contains(&fault) {
                    faults.push(fault);
                }
            }
        }
        faults
    }
}

fn is_a(kind: Kind, token: &str) -> bool {
    Kind::of(token) == Some(kind)
}

pub fn faults_of(catalogue: &Catalogue, shipped: &Shipped) -> Result<Vec<TokenFault>, NotBuilt> {
    let written = WrittenTokens::of(shipped)?;
    let colors = Colors::of(&written);
    let with_colors_of_their_own =
        written.put_into(shipped, |token| colors.written_for(&token.name));
    let examples = BuiltExamples::of(&with_colors_of_their_own)?;
    let mut faults = catalogue.faults_in_what_is_named(&written.names());
    let of_the_examples = examples.all.iter();
    faults
        .extend(of_the_examples.flat_map(|built| catalogue.faults_in_the_example(built, &colors)));
    Ok(faults)
}
