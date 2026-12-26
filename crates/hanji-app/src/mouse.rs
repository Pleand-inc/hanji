use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::told::{Button, Modifier, Modifiers, MousePhase};
use hanji_protocol::screen::{Mode, Modes, MouseReports};

use crate::keys::CSI;

const FIRST_NUMBER_OF_THE_OLD_FORM: u16 = 32;
const LARGEST_PLACE_OF_THE_OLD_FORM: u16 = 223;
const NUMBER_OF_NO_BUTTON: u16 = 3;
const NUMBER_ADDED_BY_A_MOTION: u16 = 32;
const NUMBER_ADDED_BY_OPTION: u16 = 8;
const NUMBER_ADDED_BY_CONTROL: u16 = 16;
const NUMBER_OF_THE_WHEEL_UP: u16 = 64;
const NUMBER_OF_THE_WHEEL_DOWN: u16 = 65;
const FIRST_NUMBER_OF_FURTHER_BUTTONS: u16 = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happened {
    Button(MousePhase, Button),
    WheelUp,
    WheelDown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MouseEvent {
    pub happened: Happened,
    pub modifiers: Modifiers,
    pub place: CellPlace,
}

fn number_of(button: Button) -> Option<u16> {
    match button {
        Button::Left => Some(0),
        Button::Middle => Some(1),
        Button::Right => Some(2),
        Button::Other(number @ 3..=6) => {
            Some(FIRST_NUMBER_OF_FURTHER_BUTTONS + u16::from(number) - 3)
        }
        Button::Other(_) => None,
    }
}

fn is_asked_for(phase: MousePhase, reports: MouseReports) -> bool {
    match phase {
        MousePhase::Press | MousePhase::Release => reports != MouseReports::None,
        MousePhase::Drag => matches!(reports, MouseReports::Drags | MouseReports::AllMotion),
        MousePhase::Motion => reports == MouseReports::AllMotion,
        MousePhase::PressThatActivates => false,
    }
}

impl MouseEvent {
    fn number(self, modes: Modes) -> Option<u16> {
        let of_the_event = match self.happened {
            Happened::WheelUp => NUMBER_OF_THE_WHEEL_UP,
            Happened::WheelDown => NUMBER_OF_THE_WHEEL_DOWN,
            Happened::Button(phase, _) if !is_asked_for(phase, modes.mouse) => return None,
            Happened::Button(MousePhase::Motion, _) => {
                NUMBER_OF_NO_BUTTON + NUMBER_ADDED_BY_A_MOTION
            }
            Happened::Button(MousePhase::Drag, button) => {
                number_of(button)? + NUMBER_ADDED_BY_A_MOTION
            }
            Happened::Button(MousePhase::Release, _)
                if !modes.set.hold(Mode::MouseInTheSgrForm) =>
            {
                NUMBER_OF_NO_BUTTON
            }
            Happened::Button(
                MousePhase::Press | MousePhase::Release | MousePhase::PressThatActivates,
                button,
            ) => number_of(button)?,
        };
        let held = [
            (Modifier::Option, NUMBER_ADDED_BY_OPTION),
            (Modifier::Control, NUMBER_ADDED_BY_CONTROL),
        ];
        let added = held
            .iter()
            .filter(|(modifier, _)| self.modifiers.hold(*modifier))
            .map(|(_, number)| number);
        Some(of_the_event + added.sum::<u16>())
    }

    #[must_use]
    pub fn bytes(self, modes: Modes) -> Option<Vec<u8>> {
        if modes.mouse == MouseReports::None {
            return None;
        }
        let number = self.number(modes)?;
        let column = self.place.column.saturating_add(1);
        let row = self.place.row.saturating_add(1);
        if modes.set.hold(Mode::MouseInTheSgrForm) {
            let end = match self.happened {
                Happened::Button(MousePhase::Release, _) => 'm',
                Happened::Button(
                    MousePhase::Press
                    | MousePhase::Drag
                    | MousePhase::Motion
                    | MousePhase::PressThatActivates,
                    _,
                )
                | Happened::WheelUp
                | Happened::WheelDown => 'M',
            };
            return Some(format!("{CSI}<{number};{column};{row}{end}").into_bytes());
        }
        if column > LARGEST_PLACE_OF_THE_OLD_FORM || row > LARGEST_PLACE_OF_THE_OLD_FORM {
            return None;
        }
        let mut bytes = format!("{CSI}M").into_bytes();
        for value in [number, column, row] {
            bytes.push(u8::try_from(value + FIRST_NUMBER_OF_THE_OLD_FORM).ok()?);
        }
        Some(bytes)
    }
}
