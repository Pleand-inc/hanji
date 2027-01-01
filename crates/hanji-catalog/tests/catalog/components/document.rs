#![cfg(test)]

use std::path::Path;

use hanji_app::configuration::draw::draw;
use hanji_configuration::offers;
use hanji_configuration::shipped::Shipped;

use crate::world::shipped;

pub const SHOWN: &str = "the background of the shown tab";
pub const TURNING: &str = "the sign that turns";
pub const LONG_FOLDER: &str =
    "~/work/reconcile-the-payments-of-last-month-and-send-the-settlement-report-to-us";
pub const WIDTH_OF_THE_LONG_FOLDER: f32 = 487.44;
const BACKGROUND_OF_THE_SHOWN: &str = "#cfcfd8";
const HOME_WITHOUT_A_CONFIGURATION: &str = "/no-such-home";
const RULE_THAT_ENDS_A_TEXT: &str = ".text{overflow:hidden;white-space:pre;text-overflow:ellipsis;";
const PART_OF_ITS_SIZE_THAT_A_SYLLABLE_IS_WIDER_THAN: f32 = 0.8;
const PART_OF_ITS_SIZE_THAT_A_LATIN_LETTER_IS_WIDER_THAN: f32 = 0.25;

pub struct Element {
    pub classes: Vec<String>,
    pub text: String,
    style: Vec<(String, String)>,
}

pub struct Document {
    pub whole: String,
    pub elements: Vec<Element>,
}

fn attribute(tag: &str, name: &str) -> String {
    let start = format!(" {name}=\"");
    let after = tag.split_once(&start).map(|(_, after)| after);
    let value = after.and_then(|after| after.split_once('"'));
    value.map_or_default(|(value, _)| value.to_owned())
}

impl Element {
    fn read(written: &str) -> Self {
        let (tag, after) = written.split_once('>').unwrap();
        let text = after.split('<').next().unwrap();
        let style = attribute(tag, "style");
        let style = style.split(';').map(|one| one.split_once(':').unwrap());
        Self {
            classes: attribute(tag, "class")
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            text: text.trim_end_matches('\n').to_owned(),
            style: style
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
        }
    }

    pub fn is(&self, class: &str) -> bool {
        self.classes.iter().any(|held| held == class)
    }

    pub fn styled(&self, name: &str) -> &str {
        let mut style = self.style.iter();
        let held = style.find(|(held, _)| held == name);
        held.map_or_default(|(_, value)| value.as_str())
    }

    fn points(&self, name: &str) -> f32 {
        let points = self.styled(name).strip_suffix("px").unwrap();
        points.parse().unwrap()
    }

    fn tells(&self) -> Option<String> {
        if self.is("sign") {
            return Some(TURNING.to_owned());
        }
        if self.is("at-rest") && self.styled("background") == BACKGROUND_OF_THE_SHOWN {
            return Some(SHOWN.to_owned());
        }
        Some(self.text.clone()).filter(|text| !text.is_empty())
    }
}

pub fn printed(shipped: &Shipped, arguments: &[&str]) -> String {
    let arguments: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    let language = offers::language().unwrap();
    let home = Path::new(HOME_WITHOUT_A_CONFIGURATION);
    let output = draw(&arguments, home, (&language, shipped));
    assert_eq!(output.status, 0, "{}", output.errors);
    String::from_utf8(output.out).unwrap()
}

impl Document {
    pub fn drawn_with(shipped: &Shipped, arguments: &[&str]) -> Self {
        let whole = printed(shipped, arguments);
        let (_, body) = whole.split_once("<body>").unwrap();
        let elements = body.split("<div").skip(1).map(Element::read).collect();
        Self { whole, elements }
    }

    pub fn of(name: &str) -> Self {
        Self::drawn_with(&shipped(), &["--appearance", "light", name])
    }

    pub fn tells(&self) -> Vec<String> {
        self.elements.iter().filter_map(Element::tells).collect()
    }

    pub fn grounds_at_rest(&self) -> Vec<&str> {
        let elements = self.elements.iter();
        elements
            .filter(|element| element.is("ground"))
            .filter(|element| !element.is("under-the-pointer") && !element.is("pressed"))
            .map(|element| element.styled("background"))
            .collect()
    }

    pub fn has_the_size(&self, (width, height): (u16, u16)) -> bool {
        let rule = format!("body{{position:relative;margin:0;width:{width}px;height:{height}px;");
        self.whole.contains(&rule)
    }

    pub fn ends_with_an_ellipsis(&self, text: &str) -> bool {
        let mut elements = self.elements.iter();
        let element = elements.find(|element| element.text == text).unwrap();
        let letters = text.chars().filter(|letter| letter.is_alphabetic());
        let parts_of_their_size = letters.map(|letter| {
            if letter.is_ascii() {
                PART_OF_ITS_SIZE_THAT_A_LATIN_LETTER_IS_WIDER_THAN
            } else {
                PART_OF_ITS_SIZE_THAT_A_SYLLABLE_IS_WIDER_THAN
            }
        });
        let least_width = parts_of_their_size.sum::<f32>() * element.points("font-size");
        self.cuts_with_an_ellipsis((text, least_width))
    }

    pub fn cuts_with_an_ellipsis(&self, (text, whole_width): (&str, f32)) -> bool {
        let mut elements = self.elements.iter();
        let element = elements.find(|element| element.text == text).unwrap();
        element.is("text")
            && self.whole.contains(RULE_THAT_ENDS_A_TEXT)
            && whole_width > element.points("width")
    }

    pub fn width_of(&self, text: &str) -> f32 {
        let mut elements = self.elements.iter();
        let element = elements.find(|element| element.text == text).unwrap();
        element.points("width")
    }

    pub fn shows_whole(&self, text: &str) -> bool {
        let mut elements = self.elements.iter();
        let element = elements.find(|element| element.text == text).unwrap();
        let letters = u16::try_from(text.chars().count()).unwrap();
        f32::from(letters) * element.points("font-size") < element.points("width")
    }
}
