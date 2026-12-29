use crate::pipe::fault::NotWritten;
use crate::pipe::picture::Clusters;
use crate::pipe::shape::{Area, Size};
use crate::pipe::writer::Writer;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct CellPlace {
    pub row: u16,
    pub column: u16,
}

impl CellPlace {
    fn write(self, writer: &mut Writer) {
        writer.number_of_2_bytes(self.row);
        writer.number_of_2_bytes(self.column);
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct TextOfATerminal {
    pub cell: Size,
    pub is_focused: bool,
    pub start: CellPlace,
    pub end: CellPlace,
    pub rows: Vec<Clusters>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ElementKind {
    List,
    EntryOfAList { is_selected: bool },
    Button,
    Text,
    Terminal(TextOfATerminal),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Element {
    pub number: u32,
    pub list: Option<u32>,
    pub area: Area,
    pub label: String,
    pub has_a_menu: bool,
    pub kind: ElementKind,
}

const NO_LIST: u32 = 0;

impl Element {
    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), NotWritten> {
        writer.number_of_4_bytes(self.number);
        writer.number_of_4_bytes(self.list.unwrap_or(NO_LIST));
        writer.area(self.area);
        writer.text(&self.label)?;
        writer.flag(self.has_a_menu);
        match &self.kind {
            ElementKind::List => writer.byte(1),
            ElementKind::EntryOfAList { is_selected } => {
                writer.byte(2);
                writer.flag(*is_selected);
            }
            ElementKind::Button => writer.byte(3),
            ElementKind::Text => writer.byte(4),
            ElementKind::Terminal(terminal) => {
                writer.byte(5);
                writer.size(terminal.cell);
                writer.flag(terminal.is_focused);
                terminal.start.write(writer);
                terminal.end.write(writer);
                writer.list(&terminal.rows, |writer, row| row.write(writer))?;
            }
        }
        Ok(())
    }
}
