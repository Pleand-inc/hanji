#![cfg(test)]

use hanji_configuration::pipe::shape::{Area, Color};
use hanji_configuration::pipe::told::Appearance;

use crate::components::drawn::{Drawn, area, assert_near, children_of, color, drawn};

const ROW_OF_THE_CURSOR: &str = "(let ((setting
          (find (lambda (setting) (eq? (get setting :option) :cursor-shape))
                settings-of-the-look)))
    (row-of-option setting (option-of setting free-options) look))";
const ROW_OF_THE_OPTION_KEY: &str = "(row-of-option setting-of-the-option-key (option-of setting-of-the-option-key free-options) look)";
const ROW_OF_THE_SIZE: &str = "(row-of-option setting-of-size free-size look)";
const ROW_OF_THE_NOTIFICATIONS: &str =
    "(row-of-option setting-of-notifications free-notifications look)";
const ROW_OF_A_SIZE_OF_A_FILE: &str = "(row-of-option setting-of-size size-of-a-file look)";

fn tracks_in(node: &str, (appearance, background): (Appearance, Color)) -> Vec<Vec<Drawn>> {
    let drawn = drawn(node, (464, 52), appearance);
    let parts = children_of(&drawn).into_iter();
    parts
        .filter(|part| part[0].node.style.background == Some(background))
        .map(<[Drawn]>::to_vec)
        .collect()
}

fn areas_on(track: &[Drawn]) -> Vec<Area> {
    let on_the_track = children_of(track).into_iter();
    on_the_track.map(|one| one[0].area).collect()
}

#[test]
fn what_belongs_to_one_setting_stands_side_by_side_on_one_track() {
    for (node, width, widths) in [
        (ROW_OF_THE_OPTION_KEY, 92.0, vec![44.0, 44.0]),
        (ROW_OF_THE_CURSOR, 136.0, vec![44.0, 44.0, 44.0]),
        (ROW_OF_THE_SIZE, 92.0, vec![28.0, 32.0, 28.0]),
    ] {
        let tracks = tracks_in(node, (Appearance::Light, color(0xe6_e6ea)));

        let [track] = tracks.as_slice() else {
            panic!("{node}: {tracks:?}");
        };
        let whole = &track[0];
        assert_eq!(whole.area, area((452.0 - width, 12.0), (width, 28.0)));
        assert_near(whole.node.style.radius, 6.0);
        assert_eq!(whole.node.style.borders.around, None, "{node}");
        assert_eq!(whole.node.on_click, None, "{node}");
        let mut from_the_left = whole.area.x + 2.0;
        let mut wanted = Vec::new();
        for width in widths {
            wanted.push(area((from_the_left, 14.0), (width, 24.0)));
            from_the_left += width;
        }
        assert_eq!(areas_on(track), wanted, "{node}");
    }
}

#[test]
fn a_track_and_the_chosen_one_on_it_have_colours_of_their_own_in_the_dark_appearance() {
    let tracks = tracks_in(ROW_OF_THE_CURSOR, (Appearance::Dark, color(0x2e_2e34)));

    let on_the_track = children_of(&tracks[0]);
    let backgrounds = on_the_track.iter().map(|one| one[0].node.style.background);
    assert_eq!(
        backgrounds.collect::<Vec<_>>(),
        [Some(color(0x4b_4b54)), None, None]
    );
}

#[test]
fn a_switch_and_a_value_that_a_file_sets_have_no_track() {
    for node in [ROW_OF_THE_NOTIFICATIONS, ROW_OF_A_SIZE_OF_A_FILE] {
        let tracks = tracks_in(node, (Appearance::Light, color(0xe6_e6ea)));

        assert_eq!(tracks, Vec::<Vec<Drawn>>::new(), "{node}");
    }
}
