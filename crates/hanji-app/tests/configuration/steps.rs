#![cfg(test)]

use hanji_configuration::pipe::shape::Area;
use hanji_configuration::steps::Step;

const CLOSE: usize = 0;
const WHOLE_ROW: usize = 1;
const FIRST_CHOICE: usize = 2;
const SECOND_CHOICE: usize = 3;
const LAST_CHOICE: usize = 4;
const SWITCH: usize = 5;
const PLACES: [Area; 6] = [
    at((560.0, 0.0), (28.0, 28.0)),
    at((0.0, 40.0), (600.0, 52.0)),
    at((400.0, 104.0), (60.0, 24.0)),
    at((460.0, 104.0), (60.0, 24.0)),
    at((520.0, 104.0), (60.0, 24.0)),
    at((540.0, 156.0), (40.0, 24.0)),
];

const fn at((x, y): (f32, f32), (width, height): (f32, f32)) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

fn after(step: Step, reached: usize) -> usize {
    step.place_after(Some(reached), &PLACES).unwrap()
}

#[test]
fn the_next_and_the_previous_place_go_around() {
    for place in 0..PLACES.len() {
        let next = (place + 1) % PLACES.len();
        assert_eq!(after(Step::Next, place), next);
        assert_eq!(after(Step::Previous, next), place);
    }
}

#[test]
fn a_step_up_or_down_goes_to_the_nearest_place_of_the_row_there() {
    for (step, from, to) in [
        (Step::Down, CLOSE, WHOLE_ROW),
        (Step::Down, WHOLE_ROW, FIRST_CHOICE),
        (Step::Down, FIRST_CHOICE, SWITCH),
        (Step::Up, SWITCH, LAST_CHOICE),
        (Step::Up, SECOND_CHOICE, WHOLE_ROW),
        (Step::Up, WHOLE_ROW, CLOSE),
    ] {
        assert_eq!(after(step, from), to, "{step:?} from {from}");
    }
}

#[test]
fn a_step_to_a_side_stays_in_the_row() {
    for (step, from, to) in [
        (Step::Right, FIRST_CHOICE, SECOND_CHOICE),
        (Step::Right, SECOND_CHOICE, LAST_CHOICE),
        (Step::Right, LAST_CHOICE, LAST_CHOICE),
        (Step::Left, LAST_CHOICE, SECOND_CHOICE),
        (Step::Left, FIRST_CHOICE, FIRST_CHOICE),
        (Step::Right, SWITCH, SWITCH),
    ] {
        assert_eq!(after(step, from), to, "{step:?} from {from}");
    }
}

#[test]
fn a_step_over_the_first_or_under_the_last_row_stays() {
    assert_eq!(after(Step::Up, CLOSE), CLOSE);
    assert_eq!(after(Step::Down, SWITCH), SWITCH);
}

#[test]
fn the_first_step_goes_to_the_first_place_and_a_first_step_back_to_the_last() {
    for step in [Step::Next, Step::Down, Step::Up, Step::Right, Step::Left] {
        assert_eq!(step.place_after(None, &PLACES), Some(CLOSE), "{step:?}");
    }
    assert_eq!(Step::Previous.place_after(None, &PLACES), Some(SWITCH));
}

#[test]
fn a_step_from_a_place_that_is_gone_is_a_first_step() {
    let gone = Some(PLACES.len());
    assert_eq!(Step::Previous.place_after(gone, &PLACES), Some(SWITCH));
    assert_eq!(Step::Down.place_after(gone, &PLACES), Some(CLOSE));
}

#[test]
fn without_a_place_a_step_leads_nowhere() {
    assert_eq!(Step::Next.place_after(None, &[]), None);
    assert_eq!(Step::Down.place_after(Some(0), &[]), None);
}
