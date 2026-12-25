#![cfg(test)]

use crate::world::{DAY, Device, Group, START, approve, at, remove, states};
use hanji_trust::bytes::{Unreadable, with_its_length};
use hanji_trust::{
    Body, Founding, GroupId, GroupKind, Statement, Trust, UnknownKind, are_the_same_names,
    in_composed_form, is_an_allowed_name, shown_name,
};

const KIND_OF_AN_APPROVAL: u8 = 2;
const IS_NO_ADMINISTRATOR: u8 = 0;

#[test]
fn a_name_has_one_to_sixty_four_characters_as_a_reader_counts_them() {
    assert!(is_an_allowed_name("가"));
    assert!(is_an_allowed_name(&"가".repeat(64)));
    assert!(!is_an_allowed_name(&"가".repeat(65)));
    assert!(!is_an_allowed_name(""));
    let one_character_of_two_letters = "e\u{301}";
    assert!(is_an_allowed_name(&one_character_of_two_letters.repeat(64)));
    assert!(!is_an_allowed_name(
        &one_character_of_two_letters.repeat(65)
    ));
}

#[test]
fn a_name_takes_at_most_1024_bytes() {
    let one_character_of_1023_bytes = format!("e{}", "\u{301}".repeat(511));
    assert!(is_an_allowed_name(&format!(
        "{one_character_of_1023_bytes}a"
    )));
    assert!(!is_an_allowed_name(&format!(
        "{one_character_of_1023_bytes}aa"
    )));
}

#[test]
fn the_letters_of_a_syllable_are_composed_into_it() {
    let letters_of_ga = "\u{1100}\u{1161}";
    assert_eq!(in_composed_form(letters_of_ga), "가");
    assert_eq!(in_composed_form("가.txt"), "가.txt");
}

fn approval_under_the_name(
    name: &str,
) -> impl Fn(&Device, &Group) -> Result<Statement, Unreadable> {
    move |signer, group| {
        let content = [
            vec![IS_NO_ADMINISTRATOR],
            Device::new(3, "새 맥").card.keys().to_bytes(),
            with_its_length(name.as_bytes())?,
        ];
        let body = Body::Unknown(UnknownKind {
            kind: KIND_OF_AN_APPROVAL,
            may_go_on_without_it: true,
            content: content.concat(),
        });
        let draft = signer.draft(group.id)(START + 2, body);
        draft.signed_with(&signer.signs_with_the_approval_key(&draft.text()?))
    }
}

#[test]
fn the_bytes_of_a_name_alone_are_checked_in_an_approval_of_another_member() {
    let (own, other) = (Device::new(1, "집 맥북"), Device::new(2, "회사 맥"));
    let mut group = Group::personal(&own);
    group.takes(&own)(START + 1, approve(&other));

    let of_65_characters = approval_under_the_name(&"가".repeat(65))(&other, &group).unwrap();
    assert_eq!(
        group.record.take(vec![of_65_characters.clone()]),
        [of_65_characters.identity()]
    );
    assert!(group.members().contains(&Device::new(3, "새 맥").id()));

    assert!(approval_under_the_name(&"a".repeat(1_024))(&other, &group).is_ok());
    assert!(matches!(
        approval_under_the_name(&"a".repeat(1_025))(&other, &group),
        Err(Unreadable::NameOutOfBounds)
    ));
}

#[test]
fn an_organisation_is_founded_under_a_name_of_1024_bytes_and_not_of_one_more() {
    let own = Device::new(1, "집 맥북");
    let founding_under = |name: String| {
        let draft = own.draft(GroupId::from_bytes([0; 32]))(
            START,
            Body::Found(Founding {
                kind: GroupKind::Organisation,
                name,
                founder: own.card.clone(),
            }),
        );
        draft.signed_with(&own.signs_with_the_approval_key(&draft.text()?))
    };
    let characters_of_1022_bytes = format!("{}e{}", "a".repeat(61), "\u{301}".repeat(480));

    let of_1024_bytes = founding_under(format!("{characters_of_1022_bytes}aa")).unwrap();
    let founded = Trust::of_a_new_device(*own.card.keys())
        .after(&states(&of_1024_bytes), at(START))
        .unwrap();
    assert!(founded.record(GroupKind::Organisation).is_some());

    let of_1025_bytes = format!("{characters_of_1022_bytes}a\u{E9}");
    assert_eq!(of_1025_bytes.len(), 1_025);
    assert!(matches!(
        founding_under(of_1025_bytes),
        Err(Unreadable::NameOutOfBounds)
    ));
}

#[test]
fn a_name_without_a_character_that_can_be_seen_is_not_allowed() {
    for name in [
        " ",
        "\n\r\n",
        "\u{202E}\u{200F}",
        "\u{200B}\u{FEFF}",
        " \n\u{2066}",
        "\u{3164}",
        "\u{2028}",
        "\u{FE0F}",
    ] {
        assert!(!is_an_allowed_name(name), "{name:?}");
    }
}

#[test]
fn a_name_is_shown_on_one_line_and_without_a_mark_that_turns_its_direction() {
    assert_eq!(shown_name("집\n 맥\u{202E}북\u{2028}"), "집 맥북");
    for mark in [
        '\u{61C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{2066}', '\u{2069}', '\r', '\u{7}',
    ] {
        assert_eq!(shown_name(&format!("a{mark}b")), "ab", "{mark:?}");
    }
}

#[test]
fn names_that_look_the_same_are_the_same() {
    let decomposed = "\u{110C}\u{1175}\u{11B8} \u{1106}\u{1162}\u{11A8}\u{1107}\u{116E}\u{11A8}";
    for other in [
        decomposed.to_owned(),
        "집 맥북 ".to_owned(),
        " 집 맥북".to_owned(),
        "집 맥\u{200B}북".to_owned(),
        "집\u{202E} 맥북".to_owned(),
    ] {
        assert!(are_the_same_names("집 맥북", &other), "{other:?}");
    }
    for other in ["집맥북", "집 맥", "짐 맥북", "집  맥북"] {
        assert!(!are_the_same_names("집 맥북", other), "{other:?}");
    }
}

#[test]
fn a_syllable_is_joined_from_its_first_to_its_last_letter() {
    assert!(are_the_same_names("\u{1100}\u{1161}", "가"));
    assert!(are_the_same_names("\u{1112}\u{1175}\u{11C2}", "힣"));
    assert!(are_the_same_names("가\u{11A8}", "각"));
    assert!(!are_the_same_names("각\u{11A8}", "각"));
    assert!(!are_the_same_names("가\u{11A7}", "가"));
}

#[test]
fn a_letter_and_its_marks_are_one_name_in_each_way_to_write_them() {
    for (one, other) in [
        ("Rene\u{301}의 맥", "Ren\u{E9}의 맥"),
        ("Rene\u{200B}\u{301}", "Ren\u{E9}"),
        ("a\u{307}\u{323}", "a\u{323}\u{307}"),
        ("\u{212B}", "\u{C5}"),
    ] {
        assert!(are_the_same_names(one, other), "{one:?} and {other:?}");
    }
    for (one, other) in [("Ren\u{E9}", "Rene"), ("맥 ①", "맥 1"), ("ﬁ", "fi")] {
        assert!(!are_the_same_names(one, other), "{one:?} and {other:?}");
    }
}

#[test]
fn a_new_device_with_the_name_of_a_member_is_shown_with_a_number() {
    let (founder, new) = (
        Device::new(1, "집 맥북"),
        Device::new(2, "집 맥북\u{200B} "),
    );
    let group = Group::personal(&founder);
    let name = group.record.name_of_a_new_device(&new.card);
    assert_eq!(name.shown, "집 맥북\u{200B}  (2)");
    assert!(name.is_taken);

    let other = group
        .record
        .name_of_a_new_device(&Device::new(3, "회사 맥").card);
    assert_eq!(other.shown, "회사 맥");
    assert!(!other.is_taken);
}

#[test]
fn devices_of_one_name_keep_their_numbers_after_the_first_of_them_was_removed() {
    let (founder, other) = (Device::new(1, "회사 맥"), Device::new(2, "맥 미니"));
    let (first, second) = (Device::new(3, "집 맥북"), Device::new(4, "집 맥북"));
    let mut group = Group::personal(&founder);
    group.takes(&founder)(START + 1, approve(&other));
    group.takes(&other)(START + 3, approve(&second));
    group.takes(&founder)(START + 2, approve(&first));
    let names = group.record.names();
    assert_eq!(names[&first.id()], "집 맥북");
    assert_eq!(names[&second.id()], "집 맥북 (2)");

    group.takes(&founder)(START + DAY, remove(&first));
    assert_eq!(group.record.names()[&second.id()], "집 맥북 (2)");
    let new = Device::new(5, "집 맥북");
    assert_eq!(
        group.record.name_of_a_new_device(&new.card).shown,
        "집 맥북 (3)"
    );
}
