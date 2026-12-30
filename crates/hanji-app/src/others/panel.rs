use crate::others::press::{Chosen, Press};
use crate::text_field::PartsOfTheField;

pub const FIRST_NUMBER_OF_THE_PANEL: u32 = 0x4000_0000;
pub(super) const NUMBER_OF_THE_LIST: u32 = FIRST_NUMBER_OF_THE_PANEL;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OfTheWindow {
    pub shown: Chosen,
    pub is_cut: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PanelButton {
    pub title: &'static str,
    pub press: Press,
    pub is_the_first_choice: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub text: String,
    pub notes: Vec<String>,
    pub texts: Vec<String>,
    pub press: Option<Press>,
    pub is_selected: bool,
    pub buttons: Vec<PanelButton>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Title(String, Vec<PanelButton>),
    Section(String),
    Text(String),
    QuietText(String),
    Code(String),
    Row(Row),
    Buttons(Vec<PanelButton>),
    ButtonsApart(Vec<PanelButton>),
    Field(PartsOfTheField),
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Panel {
    pub parts: Vec<Part>,
}

impl PanelButton {
    #[must_use]
    pub const fn first(title: &'static str, press: Press) -> Self {
        Self {
            title,
            press,
            is_the_first_choice: true,
        }
    }

    #[must_use]
    pub const fn other(title: &'static str, press: Press) -> Self {
        Self {
            title,
            press,
            is_the_first_choice: false,
        }
    }
}

impl Row {
    #[must_use]
    pub const fn of(text: String) -> Self {
        Self {
            text,
            notes: Vec::new(),
            texts: Vec::new(),
            press: None,
            is_selected: false,
            buttons: Vec::new(),
        }
    }
}

impl Panel {
    pub fn title(&mut self, text: impl Into<String>) {
        self.parts.push(Part::Title(text.into(), Vec::new()));
    }

    pub fn title_beside(&mut self, button: PanelButton, text: impl Into<String>) {
        self.parts.push(Part::Title(text.into(), vec![button]));
    }

    pub fn section(&mut self, text: impl Into<String>) {
        self.parts.push(Part::Section(text.into()));
    }

    pub fn text(&mut self, text: impl Into<String>) {
        self.parts.push(Part::Text(text.into()));
    }

    pub fn quiet_text(&mut self, text: impl Into<String>) {
        self.parts.push(Part::QuietText(text.into()));
    }

    pub fn row(&mut self, row: Row) {
        self.parts.push(Part::Row(row));
    }

    pub fn field(&mut self, parts: PartsOfTheField) {
        self.parts.push(Part::Field(parts));
    }

    pub fn buttons(&mut self, buttons: Vec<PanelButton>) {
        self.parts.push(Part::Buttons(buttons));
    }

    pub fn buttons_apart(&mut self, buttons: Vec<PanelButton>) {
        self.parts.push(Part::ButtonsApart(buttons));
    }
}
