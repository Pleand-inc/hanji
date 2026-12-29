#![cfg(test)]

use hanji_app::menus::MenuItem;
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::Told;
use hanji_protocol::tabs::Tab;

use crate::drawn::{labels, last_picture};
use crate::finding::searched::{bar, find, over_the_first_rows_of};
use crate::holder_of_a_test::HolderOfATest;
use crate::menus_of_commands::{choose, closed, last_menu};
use crate::pressed_keys::command;
use crate::world::{World, tab, tabs, with_a_drawer};

const SETTINGS: &str = "설정";
const COMMANDS: &str = r#"
(define-command 'settings (lambda () (open-settings)))
(define-command 'terminals (lambda () (close-settings)))
(define-command 'find (lambda () (open-find)))
(define-command 'use-font
  (lambda (words family) (log-message (string-append words " " family))))
(define-command 'fonts
  (lambda () (begin (log-message "asks for a font") (choose-font 'use-font "본문"))))
(bind-key "cmd+s" 'settings)
(bind-key "cmd+e" 'terminals)
(bind-key "cmd+g" 'find)
(bind-key "cmd+i" 'fonts)"#;
const WINDOW_WITH_THE_LIST_AT_THE_RIGHT: &str = "
(row (agent-terminal :grow 1) (agent-list :width 200))";

fn with_the_commands(tabs: Vec<Tab>) -> World {
    World::with(HolderOfATest::with(tabs), COMMANDS)
}

fn area_of_the_settings(world: &World) -> Option<Area> {
    let labels = labels(last_picture(world));
    let words = labels.iter().find(|(_, text)| *text == SETTINGS);
    words.map(|(area, _)| *area)
}

fn are_open(world: &World) -> bool {
    area_of_the_settings(world).is_some()
}

fn use_the_default_configuration(world: &mut World) {
    let item = MenuItem::UseTheDefaultConfiguration.number();
    world.tell(Told::Chosen(item));
}

fn asks_for_a_font(world: &mut World) {
    world.press_and_let_go(command("i"));
}

fn gets_the_fonts(world: &mut World) {
    let families = ["Menlo", "Monaco"].map(str::to_owned);
    world.tell(Told::TheFontsOfOneWidth(families.into()));
}

fn log_after_a_font_was_used(world: &World) -> bool {
    world.log_of_the_configuration().contains("본문 Monaco")
}

#[test]
fn a_command_opens_the_settings_in_place_of_the_find_bar() {
    let mut world = with_the_commands(tabs(1));
    find(&mut world, "error");
    world.press_and_let_go(command("s"));
    assert_eq!(bar(&world), None);
    assert!(are_open(&world));
}

#[test]
fn each_of_the_two_commands_shows_the_terminals_in_place_of_open_settings() {
    for key in ["s", "e"] {
        let mut world = with_the_commands(tabs(1));
        world.press_and_let_go(command("s"));
        assert!(are_open(&world));
        world.press_and_let_go(command(key));
        assert!(!are_open(&world));
        assert_eq!(world.session.app.scene.terminals.len(), 1);
    }
}

#[test]
fn closing_settings_that_are_closed_leaves_the_terminals() {
    let mut world = with_the_commands(tabs(1));
    world.press_and_let_go(command("e"));
    assert!(!are_open(&world));
    assert_eq!(world.session.app.scene.terminals.len(), 1);
}

#[test]
fn a_command_opens_the_find_bar_over_the_terminal_that_had_the_keyboard_before_the_settings() {
    let mut world = with_the_commands(vec![with_a_drawer(tab(1))]);
    let in_the_drawer = world.in_the_drawer(1, 1);
    world.click(1, (in_the_drawer, &[]));
    world.press_and_let_go(command("s"));

    world.press_and_let_go(command("g"));

    assert!(!are_open(&world));
    let of_the_drawer = world.area_of_the_terminal(1);
    assert_eq!(bar(&world), Some(over_the_first_rows_of(of_the_drawer)));
}

#[test]
fn a_command_that_can_open_no_find_bar_leaves_the_settings_open() {
    let mut world = with_the_commands(Vec::new());
    world.press_and_let_go(command("s"));
    world.press_and_let_go(command("g"));
    assert!(are_open(&world));
    assert_eq!(bar(&world), None);
}

#[test]
fn the_settings_stand_where_the_window_of_the_user_has_its_terminals() {
    let holder = HolderOfATest::with(tabs(1));
    let mut world = World::with_the_window(holder, WINDOW_WITH_THE_LIST_AT_THE_RIGHT);
    let of_the_agent = world.area_of_the_terminal(0);
    world.press_and_let_go(command(","));
    let settings = area_of_the_settings(&world).unwrap();
    assert_eq!((settings.x, settings.y), (of_the_agent.x, of_the_agent.y));
    assert_eq!(world.session.app.place_of_the_terminals, Some(of_the_agent));
}

#[test]
fn the_command_for_a_font_gets_its_arguments_and_the_family_after_them() {
    let mut world = with_the_commands(tabs(1));
    asks_for_a_font(&mut world);
    gets_the_fonts(&mut world);
    assert!(!log_after_a_font_was_used(&world));
    choose(&mut world, "Monaco");
    assert!(log_after_a_font_was_used(&world));
}

#[test]
fn a_configuration_that_comes_into_force_closes_the_menu_of_the_fonts() {
    let mut world = with_the_commands(tabs(1));
    asks_for_a_font(&mut world);
    gets_the_fonts(&mut world);
    use_the_default_configuration(&mut world);
    assert_eq!(closed(&world).len(), 1);
    choose(&mut world, "Monaco");
    assert!(!log_after_a_font_was_used(&world));
}

#[test]
fn fonts_that_come_after_another_configuration_open_no_menu() {
    let mut world = with_the_commands(tabs(1));
    asks_for_a_font(&mut world);
    use_the_default_configuration(&mut world);
    gets_the_fonts(&mut world);
    assert_eq!(last_menu(&world), None);
}
