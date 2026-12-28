use hanji_configuration::pipe::order::{FolderPanel, LineToChoose};

#[derive(Clone, PartialEq, Debug)]
pub struct Menu {
    pub number: u32,
    pub corner: (i32, i32),
    pub lines: Vec<LineToChoose>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ToOpen {
    Menu(Menu),
    FolderPanel(FolderPanel),
}

impl ToOpen {
    #[must_use]
    pub fn number(&self) -> u32 {
        match self {
            Self::Menu(menu) => menu.number,
            Self::FolderPanel(panel) => panel.number,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Errand {
    Open(ToOpen),
    Close { number: u32 },
}

#[must_use]
pub fn what_waits_after(errands: impl IntoIterator<Item = Errand>) -> Option<ToOpen> {
    errands
        .into_iter()
        .fold(None, |waiting: Option<ToOpen>, errand| match errand {
            Errand::Open(what) => Some(what),
            Errand::Close { number } => waiting.filter(|what| what.number() != number),
        })
}

#[must_use]
pub fn text_of_an_item(text: &str) -> String {
    text.replace('&', "&&").replace('\t', " ")
}

#[must_use]
pub fn number_of_the_item_at(index: usize) -> Option<u16> {
    index
        .checked_add(1)
        .and_then(|number| u16::try_from(number).ok())
}

#[must_use]
pub fn line_of_the_item(number: i32) -> Option<u32> {
    u32::try_from(number).ok()?.checked_sub(1)
}
