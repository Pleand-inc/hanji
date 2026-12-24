use hanji_lisp_rules::Group;

#[derive(Clone, PartialEq, Debug)]
pub enum Takes {
    Anything,
    Data { most_bytes: usize },
    Boolean,
    Integer { least: i64, most: i64 },
    Number { least: f64, most: f64 },
    Text { most_bytes: usize },
    Texts,
    Symbol,
    OneOf(Vec<String>),
    Table,
    Function,
    Object(u16),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Parameter {
    pub name: String,
    pub takes: Takes,
    pub or_false: bool,
}

impl Parameter {
    #[must_use]
    pub fn new(name: &str, takes: Takes) -> Self {
        Self {
            name: name.to_owned(),
            takes,
            or_false: false,
        }
    }

    #[must_use]
    pub fn or_false(self) -> Self {
        Self {
            or_false: true,
            ..self
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FaultsStand {
    #[default]
    AtTheCall,
    AtTheArgument,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Shape {
    pub properties: Vec<Parameter>,
    pub needed: Vec<Parameter>,
    pub optional: Vec<Parameter>,
    pub rest: Option<Parameter>,
    pub faults_stand: FaultsStand,
}

impl Shape {
    pub(crate) fn written(&self) -> String {
        let mut words = Vec::new();
        for property in &self.properties {
            words.push(format!("[{} value]", property.name));
        }
        words.extend(self.needed.iter().map(|one| one.name.clone()));
        words.extend(self.optional.iter().map(|one| format!("[{}]", one.name)));
        words.extend(self.rest.iter().map(|one| format!("{} ...", one.name)));
        words.join(" ")
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Offer {
    pub name: String,
    pub allowed: Group,
    pub shape: Shape,
    pub gives: String,
    pub sentence: String,
    pub example: String,
}
