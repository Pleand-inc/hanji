#![cfg(test)]

use crate::world::{
    committed, default_configuration, faults_with, faults_with_the_default, shipped_with,
};

const LAST_WINDOW: &str = r#"(define-window-example "창/탭 없음" (table))"#;
const BUTTON: &str = r#"(define-example
 "단추/새 탭"
 :width 60
 :height 40
 (lambda (appearance)
   (let ((look (look-in appearance)))
     (centred-on-panel
      ((button-read-as "새 탭") "새 탭" 'new-tab look)
      look))))"#;

#[test]
fn each_committed_example_is_named_by_one_entry_in_the_order_of_its_declaration() {
    let default = default_configuration();
    let declared: Vec<String> = default
        .examples
        .into_iter()
        .map(|example| example.name)
        .collect();
    let catalogue = committed();
    let mut count = 0;

    for (entry, piece) in catalogue.pieces() {
        let named = piece.names_of_examples();
        let own = declared.iter().filter(|name| named.contains(*name));
        assert_eq!(own.cloned().collect::<Vec<_>>(), named, "{entry}");
        count += named.len();
    }

    assert_eq!((declared.len(), count), (46, 46));
}

#[test]
fn an_example_without_an_entry_is_named() {
    let added = BUTTON.replace("단추/새 탭", "단추/지우기");
    let shipped = shipped_with(("examples.scm", BUTTON), &format!("{BUTTON}\n\n{added}"));

    assert_eq!(
        faults_with_the_default(&shipped),
        ["no entry names the example `단추/지우기`"]
    );
}

#[test]
fn a_state_without_its_example_is_named_with_its_entry() {
    let states = r#"["새 탭", "고르기", "닫기", "지우기"]"#;
    let faults = faults_with("components/C-3/examples", states);

    assert_eq!(
        faults,
        ["C-3 (Button): the example `단추/지우기` is not declared"]
    );
}

#[test]
fn states_in_another_order_or_named_twice_name_the_entry() {
    for states in [
        r#"["기다림", "없음", "오류", "완료", "쉬는 중", "작업 중", "꺼짐", "끝남"]"#,
        r#"["없음", "없음", "기다림", "오류", "완료", "쉬는 중", "작업 중", "꺼짐", "끝남"]"#,
    ] {
        let faults = faults_with("components/C-2/examples", states);

        assert_eq!(
            faults,
            [
                "C-2 (Mark of a state): `상태의 표시/없음` does not stand in the order of the \
                 declaration"
            ]
        );
    }
}

#[test]
fn an_example_of_the_wrong_kind_is_named_with_its_entry() {
    let of_a_window = shipped_with(
        ("examples.scm", BUTTON),
        r#"(define-window-example "단추/새 탭" (table))"#,
    );
    let of_a_node = shipped_with(
        ("examples.scm", LAST_WINDOW),
        r#"(define-example "창/탭 없음" :width 30 :height 30 (lambda (appearance) (row)))"#,
    );

    assert_eq!(
        faults_with_the_default(&of_a_window),
        [
            "C-3 (Button): `단추/새 탭` is an example of another kind",
            "C-3 (Button): `단추/새 탭` does not call `button-read-as`",
        ]
    );
    assert_eq!(
        faults_with_the_default(&of_a_node),
        ["P-1 (Window frame): `창/탭 없음` is an example of another kind"]
    );
}
