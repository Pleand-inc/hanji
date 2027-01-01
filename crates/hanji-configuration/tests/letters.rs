#![cfg(test)]

use hanji_configuration::letters::holds_as_typed;

#[test]
fn a_letter_of_two_keys_is_found_by_its_first_and_by_its_second_key() {
    for (whole, first, second) in [
        ("넋", "넉", "ㅅ"),
        ("앉", "안", "ㅈ"),
        ("않", "안", "ㅎ"),
        ("읽", "일", "ㄱ"),
        ("삶", "살", "ㅁ"),
        ("넓", "널", "ㅂ"),
        ("곬", "골", "ㅅ"),
        ("핥", "할", "ㅌ"),
        ("읊", "을", "ㅍ"),
        ("잃", "일", "ㅎ"),
        ("없", "업", "ㅅ"),
        ("과", "고", "ㅏ"),
        ("왜", "오", "ㅐ"),
        ("뇌", "노", "ㅣ"),
        ("워", "우", "ㅓ"),
        ("웨", "우", "ㅔ"),
        ("위", "우", "ㅣ"),
        ("의", "으", "ㅣ"),
    ] {
        assert!(holds_as_typed(whole, first), "{whole} {first}");
        assert!(holds_as_typed(whole, second), "{whole} {second}");
        assert!(!holds_as_typed(first, whole), "{first} {whole}");
    }
}

#[test]
fn hangul_in_one_sign_and_in_several_is_the_same() {
    for (one_sign, several) in [
        ("설정", "\u{1109}\u{1165}\u{11AF}\u{110C}\u{1165}\u{11BC}"),
        ("가힣", "\u{1100}\u{1161}\u{1112}\u{1175}\u{11C2}"),
        ("끝", "\u{1101}\u{1173}\u{11C0}"),
    ] {
        assert!(holds_as_typed(one_sign, several), "{one_sign}");
        assert!(holds_as_typed(several, one_sign), "{one_sign}");
    }
}

#[test]
fn the_letters_count_in_their_order_and_over_the_ends_of_syllables() {
    for (text, sought, is_held) in [
        ("이름", "일", true),
        ("이름", "름", true),
        ("이름", "르미", false),
        ("서랍", "랍서", false),
        ("가나", "간", true),
        ("까", "가", false),
    ] {
        assert_eq!(holds_as_typed(text, sought), is_held, "{text} {sought}");
    }
}

#[test]
fn capitals_spaces_and_hyphens_do_not_count() {
    for (text, sought, is_held) in [
        ("Claude에게 설정 맡기기", "CLAUDE에게설정", true),
        ("new-tab", "New Tab", true),
        ("new-tab", "\u{a0}-\t ", true),
        ("new-tab", "", true),
        ("new-tab", "new_tab", false),
    ] {
        assert_eq!(holds_as_typed(text, sought), is_held, "{text} {sought}");
    }
}
