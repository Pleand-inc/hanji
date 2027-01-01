#![cfg(test)]

use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, color, drawn, order};

const PLACE_OF_THE_BAR: (u16, u16) = (480, 40);
const WIDTH_OF_A_TAB: f32 = (480.0 - 56.0 - 5.0 * 4.0) / 3.0;

fn targets_with_their_texts() -> Vec<[Drawn; 2]> {
    let bar = "(tab-bar-of (view-of three-tabs (id-of-second three-tabs) appearance))";
    let drawn = drawn(bar, PLACE_OF_THE_BAR, Appearance::Light);
    let targets = drawn[1..].chunks(2);
    targets
        .map(|pair| <[Drawn; 2]>::try_from(pair.to_vec()).unwrap())
        .collect()
}

#[test]
fn the_bar_shares_its_width_between_the_tabs_and_ends_with_the_button() {
    let targets = targets_with_their_texts();

    let names = targets.iter().map(|[_, text]| text.text().text);
    assert_eq!(
        names.collect::<Vec<_>>(),
        ["로그인", "결제", "정산", "새 탭"]
    );
    let [tabs @ .., [button, _]] = targets.as_slice() else {
        panic!("{targets:?}");
    };
    let mut left_edge = 4.0;
    for [tab, name] in tabs {
        assert_near(tab.area.x, left_edge);
        assert_near(tab.area.width, WIDTH_OF_A_TAB);
        assert_eq!((tab.area.y, tab.area.height), (6.0, 28.0));
        assert_near(tab.node.style.radius, 6.0);
        assert_near(name.area.x, left_edge + 4.0);
        assert_near(name.text().size, 12.0);
        assert_eq!(name.text().color, Some(color(0x1d_1d1f)));
        left_edge += WIDTH_OF_A_TAB + 4.0;
    }
    assert_near(button.area.x, left_edge);
    let at_its_right_place = area((button.area.x, 6.0), (56.0, 28.0));
    assert_eq!(button.area, at_its_right_place);
    assert_near(button.area.x + button.area.width, 476.0);
}

#[test]
fn the_shown_tab_of_the_bar_alone_has_the_look_of_a_shown_row() {
    let targets = targets_with_their_texts();

    for ([tab, name], is_shown) in targets.iter().zip([false, true, false]) {
        let (background, under_the_pointer) = if is_shown {
            (0xcf_cfd8, 0xcf_cfd8)
        } else {
            (0xf3_f3f5, 0xde_dee4)
        };
        let style = &tab.node.style;
        assert_eq!(style.background, Some(color(background)));
        assert_eq!(style.hover_background, Some(color(under_the_pointer)));
        assert_eq!(style.pressed_background, Some(color(0xcf_cfd8)));
        assert_eq!(name.text().is_bold, is_shown);
    }
}

#[test]
fn the_clicks_of_the_bar_name_a_tab_and_open_a_new_one() {
    let targets = targets_with_their_texts();

    let orders = targets
        .iter()
        .map(|[target, _]| target.node.on_click.clone());
    let wanted = [
        order("select-tab", Some(1)),
        order("select-tab", Some(2)),
        order("select-tab", Some(3)),
        order("new-tab", None),
    ]
    .map(Some);
    assert_eq!(orders.collect::<Vec<_>>(), wanted);
}
