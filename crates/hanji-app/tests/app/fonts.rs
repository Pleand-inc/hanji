#![cfg(test)]

use hanji_app::fonts::Fonts;
use hanji_configuration::description::FontOptions;
use hanji_configuration::pipe::order::{FontOrder, Order};
use hanji_configuration::pipe::told::Metrics;

use crate::world::metrics;

fn next_order(fonts: &mut Fonts) -> Option<FontOrder> {
    match fonts.order() {
        Some(Order::UseFonts(order)) => Some(order),
        Some(_) | None => None,
    }
}

fn named(families: &[&str]) -> Vec<String> {
    families.iter().map(|family| (*family).to_owned()).collect()
}

fn described(families: &[&str], size: Option<f32>) -> Fonts {
    let mut fonts = Fonts::default();
    fonts.describe(FontOptions {
        families: named(families),
        size,
    });
    fonts
}

fn answer(fonts: &mut Fonts, families_in_use: &[&str]) {
    let number = next_order(fonts).unwrap().number;
    fonts.take(Metrics {
        families_in_use: named(families_in_use),
        ..metrics(number)
    });
}

#[test]
fn a_description_without_a_size_gives_14_points() {
    let without_a_description = FontOrder {
        number: 1,
        size: 14.0,
        families: Vec::new(),
    };
    assert_eq!(
        next_order(&mut Fonts::default()),
        Some(without_a_description)
    );
    let with_a_family = FontOrder {
        number: 1,
        size: 14.0,
        families: named(&["Hack"]),
    };
    assert_eq!(
        next_order(&mut described(&["Hack"], None)),
        Some(with_a_family)
    );
}

#[test]
fn the_fonts_are_told_once_and_again_after_a_change() {
    let mut fonts = described(&[], Some(14.0));
    assert!(fonts.order().is_some());
    assert!(fonts.order().is_none());
    fonts.make_the_text_larger();
    let order = next_order(&mut fonts).unwrap();
    assert_eq!(order.number, 2);
    assert!((order.size - 15.0).abs() < f32::EPSILON);
}

#[test]
fn the_user_goes_back_to_the_described_size() {
    let mut fonts = described(&[], Some(14.0));
    fonts.make_the_text_larger();
    fonts.make_the_text_larger();
    fonts.make_the_text_larger();
    fonts.go_back_to_the_described_size();
    assert_eq!(Some(fonts.size()), Some(14.0));
    fonts.make_the_text_smaller();
    assert_eq!(Some(fonts.size()), Some(13.0));
}

#[test]
fn a_step_stays_between_6_and_72_points() {
    let mut largest = described(&[], Some(72.0));
    largest.make_the_text_larger();
    assert_eq!(Some(largest.size()), Some(72.0));
    let mut smallest = described(&[], Some(6.0));
    smallest.make_the_text_smaller();
    assert_eq!(Some(smallest.size()), Some(6.0));
}

#[test]
fn a_new_description_of_the_same_size_keeps_the_size_of_the_user() {
    let mut fonts = described(&[], Some(14.0));
    fonts.make_the_text_larger();
    fonts.describe(FontOptions {
        families: named(&["Hack"]),
        size: Some(14.0),
    });
    assert_eq!(Some(fonts.size()), Some(15.0));
    fonts.describe(FontOptions {
        families: Vec::new(),
        size: Some(20.0),
    });
    assert_eq!(Some(fonts.size()), Some(20.0));
}

#[test]
fn only_cells_of_the_last_fonts_and_of_the_scale_of_the_window_are_used() {
    let mut fonts = Fonts::default();
    answer(&mut fonts, &["Menlo"]);
    assert!(fonts.grid(2.0).is_some());
    assert!(fonts.grid(1.0).is_none());
    fonts.make_the_text_larger();
    assert!(fonts.grid(2.0).is_none());
    let number = next_order(&mut fonts).unwrap().number;
    fonts.take(metrics(number - 1));
    assert!(fonts.grid(2.0).is_none());
    fonts.take(metrics(number));
    assert!(fonts.grid(2.0).is_some());
}

#[test]
fn a_missing_family_is_told_with_the_one_in_its_place() {
    let cases: [(&[&str], &[&str], Option<&str>); 6] = [
        (
            &["Monaco", "Hack"],
            &["Monaco"],
            Some("Hack 글꼴을 찾지 못해서 시스템 글꼴로 보여 주고 있어요"),
        ),
        (
            &["Hack", "Menlo"],
            &["Menlo"],
            Some("Hack 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요"),
        ),
        (
            &["Hack"],
            &["Menlo", "Apple SD Gothic Neo"],
            Some("Hack 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요"),
        ),
        (
            &["Menlo", "Hack", "Monaco"],
            &["Menlo", "Monaco"],
            Some("Hack 글꼴을 찾지 못해서 Monaco 글꼴로 보여 주고 있어요"),
        ),
        (
            &["Monaco", "Hack", "Menlo", "Fira Code"],
            &["Monaco", "Menlo"],
            Some("Hack, Fira Code 글꼴을 찾지 못해서 Menlo 글꼴로 보여 주고 있어요"),
        ),
        (&["Menlo"], &["Menlo"], None),
    ];
    for (families, in_use, notice) in cases {
        let mut fonts = described(families, None);
        assert_eq!(fonts.notice_of_a_missing_family(), None);
        answer(&mut fonts, in_use);
        assert_eq!(fonts.notice_of_a_missing_family().as_deref(), notice);
    }
}

#[test]
fn a_missing_family_is_told_once_for_each_configuration() {
    let mut fonts = described(&["Hack"], None);
    answer(&mut fonts, &["Menlo"]);
    assert!(fonts.notice_of_a_missing_family().is_some());
    fonts.make_the_text_larger();
    answer(&mut fonts, &["Menlo"]);
    assert!(fonts.notice_of_a_missing_family().is_none());
    fonts.describe(FontOptions {
        families: named(&["Hack"]),
        size: None,
    });
    answer(&mut fonts, &["Menlo"]);
    assert!(fonts.notice_of_a_missing_family().is_some());
}
