#![cfg(test)]

use crate::drawing::{document_of, draw_with, shipped_by_hanji};
use crate::examples::example_with;
use crate::read_document::ReadDocument;
use crate::tools::printed;
use crate::world::{DEFAULT, Home, part_with, shipped_with};

const LIST_OF_EACH_VALUE: &str = "
(define (written given)
  (cond ((string? given) given)
        ((number? given) (number->string given))
        ((symbol? given) (symbol->string given))
        (given \"#t\")
        (else \"#f\")))
(define (texts-of held names)
  (map (lambda (name)
         (text (string-append (symbol->string name) \" \" (written (get held name)))))
       names))
(define-part :agent-list
  (lambda (view)
    (column
      (map (lambda (tab)
             (texts-of tab '(:id :name :folder :place :condition :status :kind :message :seen
                             :drawer)))
           (get view :tabs))
      (texts-of (get view :window) '(:width :height :focused))
      (texts-of view '(:selected :focus :appearance :connection :device :font-size)))))";

fn window_with_the_view(view: &str) -> String {
    format!("(define-window-example \"창\" {view})")
}

fn texts_with_each_value(name: &str, view: &str) -> Vec<String> {
    let init = format!("{LIST_OF_EACH_VALUE} {}", window_with_the_view(view));
    let document = document_of((name, &init), &["창"]);
    let texts = document.texts().into_iter();
    texts
        .filter(|text| text.starts_with(':'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_document_of_each_appearance_shows_what_the_function_gave_for_it() {
    let init = example_with("(text (if (eq? appearance :dark) \"밤\" \"낮\"))");

    for (appearance, text) in [("dark", "밤"), ("light", "낮")] {
        let arguments = ["--appearance", appearance, "줄"];

        let document = document_of(("drawn-appearance", &init), &arguments);

        assert_eq!(document.texts(), [text]);
    }
}

#[test]
fn the_example_of_the_user_is_drawn_under_the_name_of_a_default_one() {
    let home = Home::named("drawn-replaced");
    home.write("init.scm", &example_with("(text \"mine\")"));
    let default = format!("{DEFAULT} {}", example_with("(text \"default\")"));

    let output = draw_with(&shipped_with(&default), (&home, &["줄"]));

    assert_eq!(ReadDocument::of(&printed(&output)).texts(), ["mine"]);
}

#[test]
fn a_window_example_shows_the_rows_of_its_tabs_in_the_default_list() {
    let home = Home::named("drawn-three-tabs");
    let view = "(table :tabs (list
                  (table :name \"로그인\" :place \"fix-login\")
                  (table :name \"결제\" :status :blocked :kind :permission)
                  (table :name \"정산\")))";
    home.write("init.scm", &window_with_the_view(view));

    let output = draw_with(&shipped_by_hanji(), (&home, &["창"]));

    let document = ReadDocument::of(&printed(&output));
    assert_eq!(
        (document.size.width, document.size.height),
        (1_200.0, 800.0)
    );
    assert_eq!(document.ruled("body", "background"), "#ffffff");
    let texts = document.texts();
    let [key_of_a_tab, key_of_the_next_to_check, key_of_the_settings] = if cfg!(windows) {
        ["Ctrl+Shift+T", "Ctrl+Alt+Shift+U", "Ctrl+Shift+,"]
    } else {
        ["⌘T", "⇧⌘U", "⌘,"]
    };
    let over_the_rows = ["+", "새 탭", key_of_a_tab, "▾"];
    let of_the_rows = ["로그인", "fix-login", "◆", "결제", "허락 필요", "정산"];
    let under_the_rows = [
        "→",
        "확인할 탭 1개",
        key_of_the_next_to_check,
        "⚙︎",
        "설정",
        key_of_the_settings,
    ];
    assert_eq!(
        texts,
        [&over_the_rows[..], &of_the_rows, &under_the_rows].concat()
    );
    let bold = document.styled("font-weight", "700").into_iter();
    let bold: Vec<&str> = bold.map(|element| element.text.as_str()).collect();
    assert_eq!(bold, ["로그인"]);
}

#[test]
fn a_window_example_shows_the_list_of_the_user() {
    let init = format!(
        "{} {}",
        part_with("(text \"내 목록\")"),
        window_with_the_view("(table)")
    );

    let document = document_of(("drawn-own-list", &init), &["창"]);

    assert_eq!(document.texts(), ["default bar", "내 목록"]);
}

#[test]
fn the_document_holds_each_value_that_the_view_gives() {
    let view = "(table
      :tabs (list (table :id 7 :name \"결제\" :folder \"~/b\" :place \"refund\" :condition :ended
                         :status :blocked :kind :auth :message \"말\" :seen #t :drawer #t))
      :selected 7
      :focus :drawer
      :window (table :width 500 :height 400 :focused #f)
      :appearance :dark
      :connection :lost
      :device \"다른 컴퓨터\"
      :font-size 20)";

    let texts = texts_with_each_value("drawn-given", view);

    assert_eq!(
        texts,
        [
            ":id 7",
            ":name 결제",
            ":folder ~/b",
            ":place refund",
            ":condition :ended",
            ":status :blocked",
            ":kind :auth",
            ":message 말",
            ":seen #t",
            ":drawer #t",
            ":width 500",
            ":height 400",
            ":focused #f",
            ":selected 7",
            ":focus :drawer",
            ":appearance :dark",
            ":connection :lost",
            ":device 다른 컴퓨터",
            ":font-size 20",
        ]
    );
}

#[test]
fn the_document_holds_the_value_of_each_name_that_the_view_leaves_out() {
    let texts = texts_with_each_value("drawn-left-out", "(table :tabs (list (table)))");

    assert_eq!(
        texts,
        [
            ":id 1",
            ":name 탭 1",
            ":folder ~/",
            ":place ",
            ":condition :running",
            ":status #f",
            ":kind #f",
            ":message #f",
            ":seen #f",
            ":drawer #f",
            ":width 1200",
            ":height 800",
            ":focused #t",
            ":selected 1",
            ":focus :agent",
            ":appearance :light",
            ":connection :attached",
            ":device 이 컴퓨터",
            ":font-size 14",
        ]
    );
}

#[test]
fn a_side_of_the_window_that_the_view_leaves_out_has_its_size_in_the_document() {
    let init = window_with_the_view("(table :window (table :width 480))");

    let document = document_of(("drawn-one-side", &init), &["창"]);

    assert_eq!((document.size.width, document.size.height), (480.0, 800.0));
}

#[test]
fn a_narrow_dark_window_shows_the_drawer_below_the_agent_terminal() {
    let view = "(table
      :tabs (list (table :drawer #t))
      :focus :drawer
      :window (table :width 480 :height 320)
      :appearance :dark)";

    let document = document_of(("drawn-narrow", &window_with_the_view(view)), &["창"]);

    assert_eq!((document.size.width, document.size.height), (480.0, 320.0));
    assert_eq!(document.ruled("body", "background"), "#101010");
    let [agent, drawer] = document.styled("background", "#101010")[..] else {
        panic!("the document shows no two terminals");
    };
    assert_eq!(drawer.area.x, agent.area.x);
    assert_eq!(drawer.area.y, agent.area.y + agent.area.height);
    assert_eq!(drawer.area.y + drawer.area.height, 320.0);
}
