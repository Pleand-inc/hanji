#![cfg(test)]

use hanji_app::contents::modes_that_no_program_set;
use hanji_app::mouse::{Happened, MouseEvent};
use hanji_configuration::pipe::elements::CellPlace;
use hanji_configuration::pipe::told::{Button, Modifier, MousePhase};
use hanji_protocol::screen::{Mode, Modes, MouseReports, SetModes};
use libghostty_vt::mouse;

use crate::comparison::{Compared, Comparison, KnownDifference};
use crate::strokes::{every_set_of_modifiers, modifiers_of_the_reference};

const WIDTH_OF_A_CELL: u16 = 10;
const HEIGHT_OF_A_CELL: u16 = 20;
const CELLS_OF_THE_WINDOW: u16 = 300;
const PLACES_ON_A_LINE: [u16; 6] = [0, 1, 94, 222, 223, 299];

const REPORTS: [(MouseReports, mouse::TrackingMode); 4] = [
    (MouseReports::None, mouse::TrackingMode::None),
    (MouseReports::Presses, mouse::TrackingMode::Normal),
    (MouseReports::Drags, mouse::TrackingMode::Button),
    (MouseReports::AllMotion, mouse::TrackingMode::Any),
];
const BUTTONS: [(Button, mouse::Button); 7] = [
    (Button::Left, mouse::Button::Left),
    (Button::Middle, mouse::Button::Middle),
    (Button::Right, mouse::Button::Right),
    (Button::Other(3), mouse::Button::Eight),
    (Button::Other(4), mouse::Button::Nine),
    (Button::Other(5), mouse::Button::Ten),
    (Button::Other(6), mouse::Button::Eleven),
];
const PHASES_OF_A_BUTTON: [(MousePhase, mouse::Action); 3] = [
    (MousePhase::Press, mouse::Action::Press),
    (MousePhase::Drag, mouse::Action::Motion),
    (MousePhase::Release, mouse::Action::Release),
];

type EventInModes = (MouseEvent, Modes);
type HappenedInBoth = (Happened, mouse::Action, Option<mouse::Button>);

fn everything_that_happens() -> Vec<HappenedInBoth> {
    let mut happened = vec![
        (
            Happened::Button(MousePhase::Motion, Button::Left),
            mouse::Action::Motion,
            None,
        ),
        (
            Happened::WheelUp,
            mouse::Action::Press,
            Some(mouse::Button::Four),
        ),
        (
            Happened::WheelDown,
            mouse::Action::Press,
            Some(mouse::Button::Five),
        ),
    ];
    for (button, of_the_reference) in BUTTONS {
        for (phase, action) in PHASES_OF_A_BUTTON {
            happened.push((
                Happened::Button(phase, button),
                action,
                Some(of_the_reference),
            ));
        }
    }
    happened
}

fn encoder_with(tracking: mouse::TrackingMode, format: mouse::Format) -> mouse::Encoder<'static> {
    let mut encoder = mouse::Encoder::new().unwrap();
    encoder
        .set_tracking_mode(tracking)
        .set_format(format)
        .set_size(mouse::EncoderSize {
            screen_width: u32::from(CELLS_OF_THE_WINDOW * WIDTH_OF_A_CELL),
            screen_height: u32::from(CELLS_OF_THE_WINDOW * HEIGHT_OF_A_CELL),
            cell_width: u32::from(WIDTH_OF_A_CELL),
            cell_height: u32::from(HEIGHT_OF_A_CELL),
            ..mouse::EncoderSize::default()
        })
        .unwrap();
    encoder
}

fn encoders_of_every_value_of_the_modes() -> Vec<(Modes, mouse::Encoder<'static>)> {
    let in_the_sgr_form = SetModes::default().with(Mode::MouseInTheSgrForm);
    let mut encoders = Vec::new();
    for (reports, tracking) in REPORTS {
        for (set, format) in [
            (SetModes::default(), mouse::Format::X10),
            (in_the_sgr_form, mouse::Format::Sgr),
        ] {
            let modes = Modes {
                set,
                mouse: reports,
                ..modes_that_no_program_set()
            };
            encoders.push((modes, encoder_with(tracking, format)));
        }
    }
    encoders
}

fn middle_of(place: CellPlace) -> mouse::Position {
    mouse::Position {
        x: f32::from(place.column * WIDTH_OF_A_CELL + WIDTH_OF_A_CELL / 2),
        y: f32::from(place.row * HEIGHT_OF_A_CELL + HEIGHT_OF_A_CELL / 2),
    }
}

fn every_place() -> Vec<CellPlace> {
    PLACES_ON_A_LINE
        .into_iter()
        .flat_map(|row| PLACES_ON_A_LINE.map(|column| CellPlace { row, column }))
        .collect()
}

fn is_with_shift(compared: &Compared<EventInModes>) -> bool {
    compared.input.0.modifiers.hold(Modifier::Shift)
}

fn is_of_a_button_without_a_number_in_the_reference(compared: &Compared<EventInModes>) -> bool {
    let is_such_a_button = matches!(
        compared.input.0.happened,
        Happened::Button(_, Button::Other(5 | 6))
    );
    is_such_a_button && compared.reference.is_empty()
}

#[test]
fn an_event_of_the_mouse_has_the_form_of_the_reference() {
    let mut comparison = Comparison::with(vec![
        KnownDifference {
            name: "Shift is not told, since an event with Shift is one of the selection",
            covers: is_with_shift,
        },
        KnownDifference {
            name: "the buttons 10 and 11 have a number",
            covers: is_of_a_button_without_a_number_in_the_reference,
        },
    ]);
    let mut encoders = encoders_of_every_value_of_the_modes();
    let places = every_place();
    for (happened, action, button) in everything_that_happens() {
        for modifiers in every_set_of_modifiers() {
            let mut event = mouse::Event::new().unwrap();
            event
                .set_action(action)
                .set_button(button)
                .set_mods(modifiers_of_the_reference(modifiers));
            for place in &places {
                event.set_position(middle_of(*place));
                let of_the_app = MouseEvent {
                    happened,
                    modifiers,
                    place: *place,
                };
                for (modes, encoder) in &mut encoders {
                    let mut reference = Vec::new();
                    encoder.encode_to_vec(&event, &mut reference).unwrap();
                    comparison.take(&Compared {
                        input: (of_the_app, *modes),
                        app: of_the_app.bytes(*modes).unwrap_or_default(),
                        reference,
                    });
                }
            }
        }
    }
    comparison.end();
}
