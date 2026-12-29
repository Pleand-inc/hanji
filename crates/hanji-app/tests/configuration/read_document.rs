#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Size};

const ATTRIBUTES_OF_AN_ELEMENT: [&str; 4] = ["class", "role", "aria-label", "style"];

type Declarations = Vec<(String, String)>;

#[derive(Clone, PartialEq, Debug)]
pub struct Element {
    pub classes: Vec<String>,
    pub name: Option<String>,
    pub text: String,
    pub area: Area,
    pub seen: Area,
    style: Declarations,
}

pub struct ReadDocument {
    pub title: String,
    pub size: Size,
    pub elements: Vec<Element>,
    rules: Vec<(String, Declarations)>,
}

fn between(text: &str, (start, end): (&str, &str)) -> String {
    let (_, after) = text.split_once(start).unwrap();
    after.split_once(end).unwrap().0.to_owned()
}

fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

fn declarations_in(text: &str) -> Declarations {
    let declarations = text.split(';').map(|one| one.split_once(':').unwrap());
    declarations
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

fn declared(declarations: &[(String, String)], name: &str) -> Option<String> {
    let mut declarations = declarations.iter();
    let held = declarations.find(|(held, _)| held == name);
    held.map(|(_, value)| value.clone())
}

fn points(declarations: &[(String, String)], name: &str) -> f32 {
    let value = declared(declarations, name).unwrap();
    value.strip_suffix("px").unwrap().parse().unwrap()
}

fn common(one: Area, other: Area) -> Area {
    let x = one.x.max(other.x);
    let y = one.y.max(other.y);
    Area {
        x,
        y,
        width: ((one.x + one.width).min(other.x + other.width) - x).max(0.0),
        height: ((one.y + one.height).min(other.y + other.height) - y).max(0.0),
    }
}

impl Element {
    fn read(tag: &str, text: &str, (around, cut): (Area, Area)) -> Self {
        let quoted: Vec<&str> = tag.strip_prefix("div").unwrap().split('"').collect();
        let attributes: Declarations = quoted
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[name, value]| {
                let name = name.trim().strip_suffix('=').unwrap();
                assert!(ATTRIBUTES_OF_AN_ELEMENT.contains(&name), "{tag}");
                (name.to_owned(), unescaped(value))
            })
            .collect();
        let style = declarations_in(&declared(&attributes, "style").unwrap());
        let area = Area {
            x: around.x + points(&style, "left"),
            y: around.y + points(&style, "top"),
            width: points(&style, "width"),
            height: points(&style, "height"),
        };
        let classes = declared(&attributes, "class").unwrap_or_default();
        Self {
            classes: classes.split_whitespace().map(str::to_owned).collect(),
            name: declared(&attributes, "aria-label")
                .filter(|_| declared(&attributes, "role").as_deref() == Some("group")),
            text: unescaped(text),
            area,
            seen: common(cut, area),
            style,
        }
    }

    pub fn is(&self, class: &str) -> bool {
        self.classes.iter().any(|held| held == class)
    }

    pub fn styled(&self, name: &str) -> String {
        declared(&self.style, name).unwrap_or_default()
    }
}

fn elements_in(body: &str, whole: Area) -> Vec<Element> {
    let mut elements: Vec<Element> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for piece in body.split('<').skip(1) {
        let (tag, text) = piece.split_once('>').unwrap();
        if tag == "/div" {
            open.pop().unwrap();
            continue;
        }
        let around = open.last().map_or((whole, whole), |number| {
            let around: &Element = &elements[*number];
            assert!(around.is("cut"), "{body}");
            (around.area, around.seen)
        });
        open.push(elements.len());
        elements.push(Element::read(tag, text, around));
    }
    assert_eq!(open, Vec::<usize>::new());
    elements
}

impl ReadDocument {
    pub fn of(document: &str) -> Self {
        let rules: Vec<(String, Declarations)> =
            between(document, ("<style>\n", "\n</style>\n</head>"))
                .lines()
                .map(|line| {
                    let (selector, rest) = line.split_once('{').unwrap();
                    let declarations = rest.strip_suffix('}').unwrap();
                    (selector.to_owned(), declarations_in(declarations))
                })
                .collect();
        let (_, of_the_body) = rules.iter().find(|(held, _)| held == "body").unwrap();
        let size = Size {
            width: points(of_the_body, "width"),
            height: points(of_the_body, "height"),
        };
        let body = between(document, ("<body>\n", "</body>"));
        Self {
            title: unescaped(&between(document, ("<title>", "</title>"))),
            size,
            elements: elements_in(&body, Area::at_the_origin(size)),
            rules,
        }
    }

    pub fn selectors(&self) -> Vec<&str> {
        self.rules
            .iter()
            .map(|(selector, _)| selector.as_str())
            .collect()
    }

    pub fn ruled(&self, selector: &str, name: &str) -> String {
        let mut rules = self.rules.iter();
        let (_, declarations) = rules.find(|(held, _)| held == selector).unwrap();
        declared(declarations, name).unwrap_or_default()
    }

    pub fn styled(&self, name: &str, value: &str) -> Vec<&Element> {
        let elements = self.elements.iter();
        elements
            .filter(|element| element.styled(name) == value)
            .collect()
    }

    pub fn of_the_class(&self, class: &str) -> Vec<&Element> {
        let elements = self.elements.iter();
        elements.filter(|element| element.is(class)).collect()
    }

    pub fn texts(&self) -> Vec<&str> {
        let texts = self.of_the_class("text").into_iter();
        texts
            .map(|element| element.text.as_str())
            .filter(|text| !text.is_empty())
            .collect()
    }

    pub fn names(&self) -> Vec<&str> {
        let elements = self.elements.iter();
        elements
            .filter_map(|element| element.name.as_deref())
            .collect()
    }
}
