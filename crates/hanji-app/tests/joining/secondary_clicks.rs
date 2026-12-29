#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_configuration::pipe::told::{Button, Modifier, Mouse, MousePhase, Told};
use hanji_protocol::screen::{Mode, Modes, MouseReports};

use crate::drawn::{PLAIN_WINDOW, area, described, fills_of, last_picture, opaque};
use crate::menus_of_commands::click_secondarily;
use crate::typing::{NO_CHANGE, changes};
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, World, cell, modes, row_of_the_list, tabs};

const COMMANDS: &str = r#"
(define-command 'new-tab (lambda () (open-tab)))
(define-command 'ask (lambda (what) (log-message (string-append "asked for " what))))"#;
const BUTTON: &str = "(row (row :width 100 :on-click '(new-tab) (text \"새 탭\")))";
const ROWS: &str = r##"
(column (map (lambda (tab)
               (row :height 20 :label (get tab :name) :hover-background "#334455"
                    :on-click (list 'show (get tab :id))
                    :on-secondary-click (list 'ask (get tab :name))
                 (text (get tab :name))))
             (get view :tabs)))"##;
const A_TEXT_WITH_ITS_OWN: &str = "
(column (row :height 20 :on-secondary-click '(ask \"the row\")
          (text :width 100 \"없음\")
          (text :width 100 :on-secondary-click '(ask \"the text\") \"있음\")))";
const TERMINAL_IN_A_NODE: &str = "
(row (agent-list :width 200)
     (column :grow 1 :on-secondary-click '(ask \"the terminal\") (tab-bar :height 30)
       (agent-terminal :grow 1)))";
const HOVER: Color = opaque(0x33, 0x44, 0x55);
const CSI: &str = "\u{1B}[";

fn asked_for(world: &World) -> Vec<String> {
    let log = world.log_of_the_configuration();
    let asked = log.lines().filter_map(|line| line.split_once("asked for "));
    asked.map(|(_, what)| what.trim().to_owned()).collect()
}

fn with_the_list(list: &str) -> World {
    let mut world = described((tabs(3), COMMANDS), [PLAIN_WINDOW, BUTTON, list]);
    world.forget();
    world
}

fn with_the_terminal_in_a_node() -> World {
    let parts = [TERMINAL_IN_A_NODE, "(row)", "(row)"];
    described((tabs(1), COMMANDS), parts)
}

fn press(world: &mut World, point: Point) {
    let mouse = world.mouse((MousePhase::Press, 1), point);
    world.tell(Told::Mouse(Mouse {
        button: Button::Right,
        ..mouse
    }));
}

#[test]
fn each_way_of_a_secondary_click_runs_its_command_at_the_press_and_not_that_of_a_click() {
    let mut world = with_the_list(ROWS);
    press(&mut world, row_of_the_list(1));
    assert_eq!(asked_for(&world), ["탭 2"]);

    let with_control = (row_of_the_list(2), &[Modifier::Control][..]);
    world.press_at(1, with_control);
    assert_eq!(asked_for(&world), ["탭 2", "탭 3"]);
    world.let_go_at(1, with_control);
    assert_eq!(asked_for(&world), ["탭 2", "탭 3"]);
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn a_node_without_a_command_for_a_secondary_click_does_nothing() {
    let mut world = with_the_list(ROWS);
    let on_the_button = Point { x: 50.0, y: 15.0 };
    click_secondarily(&mut world, on_the_button);
    assert_eq!(changes(&world), NO_CHANGE);
    assert_eq!(asked_for(&world), Vec::<String>::new());
}

#[test]
fn the_innermost_command_for_a_secondary_click_runs_alone() {
    let mut world = with_the_list(A_TEXT_WITH_ITS_OWN);
    let in_the_row = |x| Point { x, y: 40.0 };
    click_secondarily(&mut world, in_the_row(50.0));
    assert_eq!(asked_for(&world), ["the row"]);
    click_secondarily(&mut world, in_the_row(150.0));
    assert_eq!(asked_for(&world), ["the row", "the text"]);
}

#[test]
fn voice_over_runs_the_command_as_a_secondary_click_does() {
    let mut world = with_the_list(ROWS);
    world.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
    let with_a_menu: Vec<&str> = world
        .elements()
        .iter()
        .filter(|element| element.has_a_menu)
        .map(|element| element.label.as_str())
        .collect();
    assert_eq!(with_a_menu, ["탭 1", "탭 2", "탭 3"]);

    let row = world.told_number_of("탭 2");
    world.tell(Told::AskedForTheMenuOf(row));

    assert_eq!(asked_for(&world), ["탭 2"]);
    assert_eq!(world.shown_tab(), Some(1));
}

#[test]
fn a_secondary_click_leaves_the_look_and_the_place_of_each_row() {
    let mut world = with_the_list(ROWS);
    let places =
        |world: &World| -> Vec<Area> { world.elements().iter().map(|held| held.area).collect() };
    let background = |world: &World| {
        let row = area((0.0, 50.0), (200.0, 20.0));
        fills_of(last_picture(world), row)
    };
    let before = places(&world);
    world.move_to((row_of_the_list(1), &[]));
    assert_eq!(background(&world), [HOVER]);

    for phase in [MousePhase::Press, MousePhase::Release] {
        let mouse = world.mouse((phase, 1), row_of_the_list(1));
        world.tell(Told::Mouse(Mouse {
            button: Button::Right,
            ..mouse
        }));
        assert_eq!(background(&world), [HOVER], "{phase:?}");
        assert_eq!(places(&world), before, "{phase:?}");
    }
}

#[test]
fn a_program_that_asked_for_the_mouse_gets_each_way_of_a_secondary_click() {
    let mut world = with_the_terminal_in_a_node();
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::Presses,
            ..modes(&[Mode::MouseInTheSgrForm])
        },
    );
    world.forget();
    click_secondarily(&mut world, cell(1, 4));
    assert_eq!(world.typed(10), format!("{CSI}<2;2;5M{CSI}<2;2;5m"));
    world.click(1, (cell(1, 4), &[Modifier::Control]));
    assert_eq!(world.typed(10), format!("{CSI}<16;2;5M{CSI}<16;2;5m"));
    assert_eq!(asked_for(&world), Vec::<String>::new());
}

#[test]
fn a_secondary_click_over_a_terminal_without_the_mouse_runs_no_command() {
    const CONTROL: &[Modifier] = &[Modifier::Control];
    let mut world = with_the_terminal_in_a_node();
    world.show(10, &["word"]);
    world.forget();
    click_secondarily(&mut world, cell(1, 0));
    assert_eq!(world.session.app.scene.terminals[0].selection, None);

    world.press_at(1, (cell(0, 0), CONTROL));
    world.drag_to((cell(3, 0), CONTROL));
    world.let_go_at(1, (cell(3, 0), CONTROL));

    assert_eq!(world.copied(), ["word"]);
    assert_eq!(world.typed(10), "");
    assert_eq!(asked_for(&world), Vec::<String>::new());
}
