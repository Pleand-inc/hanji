use hanji_system::Size;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct TerminalNumber(pub u64);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Room {
    pub columns: u16,
    pub rows: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

impl From<Room> for Size {
    fn from(room: Room) -> Self {
        Self {
            columns: room.columns,
            rows: room.rows,
            cell_width: room.cell_width,
            cell_height: room.cell_height,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Command {
    pub program: String,
    pub arguments: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Wanted {
    Agent(Command),
    DrawerShell,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StartRequest {
    pub terminal: TerminalNumber,
    pub wanted: Wanted,
    pub folder: String,
    pub room: Room,
}
