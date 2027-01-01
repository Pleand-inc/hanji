#![cfg(test)]

use std::fs;
use std::path::{Path, absolute};

use hanji_app::addresses::{Opening, name_without_local, opening_of};
use hanji_app::contents::Contents;
use hanji_app::contents::text::Position;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::Item;
use hanji_configuration::pipe::told::Modifier;
use hanji_protocol::numbers::{LinkNumber, Size};
use hanji_protocol::row::{Cell, FurtherPoints, Link, Row, Style};
use hanji_protocol::screen::{Modes, MouseReports, Screen};

use crate::configured_looks::last_picture;
use crate::world::{COLUMNS, World, cell, no_modes, row_of, tabs, wrapped};

const COMMAND: &[Modifier] = &[Modifier::Command];
const WIDTH_BESIDE_THE_ADDRESS: f32 = 16.0;
const OF_ANOTHER_COMPUTER: &str = "다른 컴퓨터의 파일이라 열 수 없어요";
const GONE: &str = "파일을 찾지 못했어요. 옮겼거나 지웠는지 확인해 주세요";
const OF_ANOTHER_KIND: &str = "http, https, mailto, file 주소만 열 수 있어요";

pub fn linked(text: &str, address: &str) -> Row {
    let mut row = Row::default();
    let style = Style {
        link: Some(LinkNumber(1)),
        ..Style::default()
    };
    for letter in text.chars() {
        row.add(Cell::OneCell(letter), style);
    }
    row.links.push(Link {
        number: LinkNumber(1),
        address: address.to_owned(),
    });
    row
}

fn with_rows(rows: Vec<Row>) -> World {
    let mut world = World::of(tabs(1));
    world.show_rows(10, rows);
    world.forget();
    world
}

fn with_a_link() -> World {
    let mut row = linked("https://example.com", "https://example.org/a");
    row.add(Cell::Empty, Style::default());
    with_rows(vec![row])
}

pub fn opened(world: &World) -> Vec<&str> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::Open { address, .. } = order {
                Some(address.as_str())
            } else {
                None
            }
        })
        .collect()
}

pub fn underlines_a_link(world: &World) -> bool {
    world.session.app.scene.terminals[0]
        .link_under_the_pointer
        .is_some()
}

#[test]
fn a_link_under_the_pointer_shows_its_address_while_command_is_held() {
    let mut world = with_a_link();
    for lets_command_go in [true, false] {
        world.move_to((cell(3, 0), COMMAND));
        assert!(underlines_a_link(&world));
        assert_eq!(
            world.address_under_the_pointer(),
            Some("https://example.org/a")
        );
        if lets_command_go {
            world.hold(&[]);
        } else {
            world.move_to((cell(40, 0), COMMAND));
        }
        assert!(!underlines_a_link(&world));
        assert_eq!(world.address_under_the_pointer(), None);
    }
}

#[test]
fn only_a_click_with_command_opens_a_link() {
    for (held, addresses) in [(COMMAND, vec!["https://example.org/a"]), (&[], vec![])] {
        let mut world = with_a_link();
        world.click(1, (cell(3, 0), held));
        assert_eq!(opened(&world), addresses);
    }
}

#[test]
fn a_program_with_the_mouse_gets_nothing_of_a_click_on_a_link() {
    let mut world = with_a_link();
    world.use_modes(
        10,
        Modes {
            mouse: MouseReports::Presses,
            ..no_modes()
        },
    );
    world.forget();
    world.click(1, (cell(3, 0), COMMAND));
    assert_eq!(opened(&world), ["https://example.org/a"]);
    world.press_at(1, (cell(3, 0), COMMAND));
    world.drag_to((cell(40, 3), COMMAND));
    world.let_go_at(1, (cell(40, 3), COMMAND));
    assert_eq!(opened(&world).len(), 1);
    assert_eq!(world.typed(10), "");
}

#[test]
fn an_address_in_a_row_is_a_link_without_what_surrounds_it() {
    let cases = [
        ("see http://example.com/a now", 6, "http://example.com/a"),
        ("https://example.com/a를 보세요", 6, "https://example.com/a"),
        ("(https://example.com/a).", 6, "https://example.com/a"),
        ("https://example.com/a_(b)", 6, "https://example.com/a_(b)"),
    ];
    for (text, column, address) in cases {
        let mut world = with_rows(vec![row_of(text)]);
        world.click(1, (cell(column, 0), COMMAND));
        assert_eq!(opened(&world), [address]);
    }
}

#[test]
fn an_address_goes_on_over_a_wrapped_row_and_not_over_a_line_end() {
    let beginning = "https://example.com/";
    let left = usize::from(COLUMNS) - beginning.len();
    let first = format!("{beginning}{}", "a".repeat(left));
    let mut world = with_rows(vec![wrapped(&first), row_of("/b")]);
    let whole = format!("{first}/b");
    world.click(1, (cell(3, 0), COMMAND));
    world.click(1, (cell(1, 1), COMMAND));
    assert_eq!(opened(&world), [whole.as_str(), whole.as_str()]);

    let mut world = with_rows(vec![row_of("https://example.com/a"), row_of("/b")]);
    world.move_to((cell(3, 0), COMMAND));
    assert_eq!(
        world.address_under_the_pointer(),
        Some("https://example.com/a")
    );
}

#[test]
fn an_address_of_more_than_2083_bytes_is_no_link() {
    let mut world = World::of(tabs(1));
    let mut has_a_link = |bytes: usize| {
        let address = format!("https://example.com/{}", "a".repeat(bytes - 20));
        let (first, rest) = address.split_at(1_000);
        let (second, last) = rest.split_at(1_000);
        let rows = vec![wrapped(first), wrapped(second), row_of(last)];
        let screen = world.screen_of(10, rows);
        let mut contents = Contents::default();
        contents.take(Screen {
            size: Size {
                columns: 1_000,
                rows: 3,
            },
            ..screen
        });
        let link = contents.link_at(Position { row: 0, column: 3 });
        link.is_some_and(|link| link.address == address)
    };
    assert!(has_a_link(2_083));
    assert!(!has_a_link(2_084));
}

#[test]
fn an_address_of_the_web_or_of_mail_is_opened_in_its_app() {
    for address in [
        "https://example.com",
        "http://example.com",
        "mailto:ada@example.com",
    ] {
        let opening = Opening::InItsApp(address.to_owned());
        assert_eq!(opening_of(address, "mac"), opening);
    }
}

#[test]
fn a_file_is_shown_in_the_finder_only_when_it_is_of_this_computer_and_there() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let shown = Opening::InTheFinder(path.to_owned());
    let cases = [
        (format!("file://{path}"), shown.clone()),
        (format!("file://mac.local{path}"), shown),
        (
            format!("file://other{path}"),
            Opening::Refused(OF_ANOTHER_COMPUTER),
        ),
        (format!("file://{path}.gone"), Opening::Refused(GONE)),
        (
            "ssh://example.com".to_owned(),
            Opening::Refused(OF_ANOTHER_KIND),
        ),
    ];
    for (address, opening) in cases {
        assert_eq!(opening_of(&address, "mac"), opening);
    }
}

#[test]
fn a_computer_has_the_name_of_its_host_without_local() {
    for host in ["jisu-macbook.local", "jisu-macbook"] {
        assert_eq!(name_without_local(host), "jisu-macbook");
    }
}

#[test]
fn a_path_without_a_slash_is_looked_for_in_the_folder_in_which_the_app_was_started() {
    let Opening::InTheFinder(shown) = opening_of("file:Cargo.toml", "mac") else {
        panic!("the file is not shown in the Finder");
    };
    let in_the_folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert_eq!(absolute(shown).unwrap(), in_the_folder);
}

#[test]
fn an_address_that_is_longer_than_a_row_is_drawn_whole_in_a_place_that_cuts_it() {
    let address = format!("https://example.org/{}", "a".repeat(200));
    let mut world = with_rows(vec![linked("https://example.com", &address)]);
    world.move_to((cell(3, 0), COMMAND));
    let places: Vec<f32> = last_picture(&world)
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Label { area, text, .. } = item {
                (*text == address).then_some(area.width)
            } else {
                None
            }
        })
        .collect();
    let width_of_the_terminal = world.area_of_the_terminal(0).width;
    assert_eq!(places, [width_of_the_terminal - WIDTH_BESIDE_THE_ADDRESS]);
}

#[test]
fn a_click_opens_an_address_of_the_web_or_of_mail_in_its_app() {
    for address in [
        "https://example.com",
        "http://example.com",
        "mailto:ada@example.com",
    ] {
        let mut world = with_rows(vec![linked("there", address)]);
        world.click(1, (cell(2, 0), COMMAND));
        assert_eq!(opened(&world), [address]);
    }
}

#[test]
fn a_click_on_a_file_of_this_computer_shows_it_in_the_finder_and_opens_nothing() {
    let mut world = World::of(tabs(1));
    let file = world.folder.join("run.command");
    fs::write(&file, "").unwrap();
    let path = file.to_str().unwrap().to_owned();
    let address = format!("file://{path}");
    world.show_rows(10, vec![linked("there", &address)]);
    world.forget();
    world.click(1, (cell(2, 0), COMMAND));
    assert!(world.has_told(&Order::ShowInTheFinder(path)));
    assert_eq!(opened(&world), [""; 0]);
}

#[test]
fn an_address_ends_before_a_letter_with_a_combining_accent() {
    let mut row = row_of("https://example.com/cafe/b");
    let column = u16::try_from("https://example.com/caf".len()).unwrap();
    row.further_points.push(FurtherPoints {
        column,
        points: vec!['\u{301}'],
    });
    let mut world = with_rows(vec![row]);
    world.click(1, (cell(6, 0), COMMAND));
    assert_eq!(opened(&world), ["https://example.com/caf"]);
}

#[test]
fn an_address_that_is_not_opened_is_told_in_a_notice() {
    let mut world = with_rows(vec![linked("there", "ssh://example.com")]);
    world.click(1, (cell(2, 0), COMMAND));
    world.move_to((cell(40, 3), &[]));
    assert_eq!(opened(&world), [""; 0]);
    assert_eq!(world.notice(), Some(OF_ANOTHER_KIND));
}
