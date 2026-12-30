#![cfg(test)]

use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::picture::{CursorForm, Item, Picture};
use hanji_configuration::pipe::shape::{Area, Color, Point};
use hanji_protocol::tabs::Tab;

use crate::holder_of_a_test::HolderOfATest;
use crate::world::World;

pub const PLAIN_WINDOW: &str = "
(column
  (tab-bar :height 30)
  (row :grow 1
    (agent-list :width 200)
    (agent-terminal :grow 1)))";
pub const LIST_THAT_MARKS_THE_SHOWN_TAB: &str = r##"
(scroll
  (map (lambda (tab)
         (row :height 20
              :background (if (eqv? (get tab :id) (get view :selected)) "#aaccff" "#eeeeee")
              :on-click (list 'show (get tab :id))
              :on-double-click (list 'rename (get tab :id))
           (text :grow 1 :name-of (get tab :id) (get tab :name))))
       (get view :tabs)))"##;
const WIDEST_BOX: f32 = 608.0;
const HEIGHT_OF_THE_TEXT_IN_A_BOX: f32 = 36.5;
const BLANK_OVER_AND_UNDER_THE_TEXT: f32 = 12.0;
const BLANK_UNDER_A_BOX: f32 = 8.0;
pub const MARKED: Color = opaque(0xaa, 0xcc, 0xff);
pub const UNMARKED: Color = opaque(0xee, 0xee, 0xee);

const COMMANDS: &str = r#"
(define-command 'show (lambda (id) (select-tab id)))
(define-command 'rename (lambda (id) (edit-name id)))
(define-command 'rename-shown (lambda () (edit-name (get (view) :selected))))
(bind-key "cmd+1" 'show 1)
(bind-key "cmd+2" 'show 2)
(bind-key "cmd+3" 'show 40)
(bind-key "cmd+r" 'rename-shown)
(set-options!
  :new-tab-folder "~/"
  :new-tab-command '("claude")
  :notifications #t
  :font-size 14)"#;

pub const fn opaque(red: u8, green: u8, blue: u8) -> Color {
    Color {
        red,
        green,
        blue,
        alpha: u8::MAX,
    }
}

pub fn area((x, y): (f32, f32), (width, height): (f32, f32)) -> Area {
    Area {
        x,
        y,
        width,
        height,
    }
}

pub fn described(
    (tabs, more): (Vec<Tab>, &str),
    [window, tab_bar, agent_list]: [&str; 3],
) -> World {
    let parts: String = [
        (":window", window),
        (":tab-bar", tab_bar),
        (":agent-list", agent_list),
    ]
    .map(|(name, node)| format!("(define-part {name} (lambda (view) {node}))\n"))
    .concat();
    let configuration = format!("{COMMANDS}\n{parts}{more}");
    let mut world = World::described_by(HolderOfATest::with(tabs), configuration);
    world.begin_the_holder();
    world.show_the_window();
    world
}

pub fn pictures(world: &World) -> Vec<&Picture> {
    world
        .orders
        .iter()
        .filter_map(|order| {
            if let Order::Draw { picture, .. } = order {
                Some(picture)
            } else {
                None
            }
        })
        .collect()
}

pub fn last_picture(world: &World) -> &Picture {
    pictures(world).pop().unwrap()
}

pub fn fills_of(picture: &Picture, wanted: Area) -> Vec<Color> {
    picture
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Fill { area, color, .. } = item {
                (*area == wanted).then_some(*color)
            } else {
                None
            }
        })
        .collect()
}

pub fn has_a_text_in_a_box_at_the_end_of_the_terminal(world: &World, place: usize) -> bool {
    let terminal = world.area_of_the_terminal(place);
    let width = terminal.width.min(WIDEST_BOX);
    let room = terminal.height - BLANK_UNDER_A_BOX;
    let height = room.min(HEIGHT_OF_THE_TEXT_IN_A_BOX + 2.0 * BLANK_OVER_AND_UNDER_THE_TEXT);
    let whole = area(
        (
            terminal.x + (terminal.width - width) / 2.0,
            terminal.y + room - height,
        ),
        (width, height),
    );
    let picture = last_picture(world);
    let lines_in_the_box = labels(picture).into_iter().filter(|(line, _)| {
        line.x >= whole.x
            && line.x + line.width <= whole.x + whole.width
            && line.y >= whole.y
            && line.y + line.height <= whole.y + whole.height
    });
    fills_of(picture, whole).len() == 1 && lines_in_the_box.count() == 2
}

pub fn labels(picture: &Picture) -> Vec<(Area, &str)> {
    picture
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Label { area, text, .. } = item {
                Some((*area, text.as_str()))
            } else {
                None
            }
        })
        .collect()
}

pub fn cursors(picture: &Picture) -> Vec<(Point, CursorForm, Color)> {
    picture
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Cursor {
                point, form, color, ..
            } = item
            {
                Some((*point, *form, *color))
            } else {
                None
            }
        })
        .collect()
}
