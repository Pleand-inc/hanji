use std::time::{Duration, Instant};

use hanji_protocol::numbers::{Room, Size, TerminalNumber};
use hanji_protocol::viewer::NewRoom;

use crate::drawing::grid;

const REST_THAT_SETTLES_A_ROOM: Duration = Duration::from_millis(100);

pub type RoomOfATerminal = (TerminalNumber, Room);

#[must_use]
pub fn room_told(room: grid::Room) -> Option<Room> {
    let size = Size {
        columns: room.dimensions.columns,
        rows: room.dimensions.rows,
    };
    (size.columns > 0 && size.rows > 0).then_some(Room {
        size,
        width_of_a_cell: room.width_of_a_cell_in_pixels,
        height_of_a_cell: room.height_of_a_cell_in_pixels,
    })
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Rooms {
    told: Vec<RoomOfATerminal>,
    settling: Option<(Vec<RoomOfATerminal>, Instant)>,
}

impl Rooms {
    pub fn note_what_is_shown(&mut self, shown: Vec<RoomOfATerminal>) {
        self.told = shown;
        self.settling = None;
    }

    pub fn new_rooms(
        &mut self,
        wanted: &[RoomOfATerminal],
        (is_moving, now): (bool, Instant),
    ) -> Vec<NewRoom> {
        let changed: Vec<RoomOfATerminal> = wanted
            .iter()
            .filter(|room| !self.told.contains(room))
            .copied()
            .collect();
        if changed.is_empty() {
            self.settling = None;
            return Vec::new();
        }
        if is_moving {
            let since = match &self.settling {
                Some((settling, since)) if *settling == changed => *since,
                Some(_) | None => now,
            };
            if now < since + REST_THAT_SETTLES_A_ROOM {
                self.settling = Some((changed, since));
                return Vec::new();
            }
        }
        self.note_what_is_shown(wanted.to_vec());
        changed
            .into_iter()
            .map(|(terminal, room)| NewRoom { terminal, room })
            .collect()
    }

    #[must_use]
    pub fn next_change(&self) -> Option<Instant> {
        self.settling
            .as_ref()
            .map(|(_, since)| *since + REST_THAT_SETTLES_A_ROOM)
    }
}
