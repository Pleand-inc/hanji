#![cfg(test)]

use hanji_catalog::catalogue::Catalogue;
use hanji_catalog::components::fault::ComponentFault;
use hanji_catalog::components::joined::faults_of;
use hanji_catalog::examples::BuiltExamples;
use hanji_catalog::property::Property;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::Shipped;

use crate::json::Json;
use crate::world::{catalogue_after, changed, committed, shipped, shipped_with, text_of};

const ROWS_OF_THE_LIST: [&str; 2] = ["에이전트 목록/탭 여럿", "목록의 줄/작업 중"];
const CALL_OF_A_ROW: &str = "(row-of tab (equal? (get tab :id) marked) look)";
const IS_THE_FIRST: &str = "(equal? (get tab :id) (id-at 1 (get view :tabs)))";
const IS_NOT_THE_LAST: &str = "(not (equal? (get tab :id) (id-at 5 (get view :tabs))))";
const CALL_OF_THE_BUTTON: &str = "(button-of \"새 탭\" 'new-tab look)";
const NO_ROW: &str = "#f";
const IS_OF_THE_FIRST_GROUP: &str = "(memq setting settings-of-the-start)";
const ANOTHER_HEIGHT: (&str, &str) = (":size-setting)", ":size-row)");
const ANOTHER_GAP: (&str, &str) = (":spacing-setting)", ":spacing-control)");
const ANOTHER_ALIGNMENT: (&str, &str) = (":align :center", ":align :start");
const LIST_IN_THE_WINDOW: &str = "(agent-list
      :width (get sizes :size-list)
      :background (get look :color-background-panel)
      :border-right (get look :color-border-edge))";
const LIST_WITHOUT_ITS_LINES: &str = "(column
      :width (get sizes :size-list)
      :background (get look :color-background-panel)
      :border-right (get look :color-border-edge)
      (scroll
       :grow 1
       :padding (get sizes :spacing-list)
       :gap (get sizes :spacing-rows)
       (map (lambda (tab) (row-of tab (is-shown tab view) look))
            (get view :tabs))))";
const A_PADDING_OF_ITS_OWN: &str = ":padding (get sizes :spacing-track)\n     ";

fn faults(catalogue: &Catalogue, shipped: &Shipped) -> Vec<ComponentFault> {
    faults_of(catalogue, &BuiltExamples::of(shipped).unwrap())
}

fn definition_of(function: &str) -> String {
    let text = text_of(&shipped(), "components.scm");
    let start = format!("(define ({function} ");
    let (_, after) = text.split_once(&start).unwrap();
    let (body, _) = after.split_once("\n\n").unwrap_or((after, ""));
    format!("{start}{body}")
}

fn with_a_function_of_its_own(
    (file, call): (&str, &str),
    (function, own_call): (&str, &str),
    (before, after): (&str, &str),
) -> Shipped {
    let own = definition_of(function).replacen(function, "own-one", 1);
    assert_eq!(own.matches(before).count(), 1, "`{before}` in {own}");
    let own = own.replace(before, after);
    let shipped = shipped_with((file, call), own_call);
    let text = format!("{own}\n\n{}", text_of(&shipped, file));
    shipped.with_the_text(file, &text).unwrap()
}

fn list_with_rows_of_its_own(before: &str, after: &str) -> Shipped {
    let place = ("agent-list.scm", CALL_OF_A_ROW);
    let own_call = CALL_OF_A_ROW.replace("row-of", "own-one");
    with_a_function_of_its_own(place, ("row-of", &own_call), (before, after))
}

fn settings_with_rows_of_their_own(
    function: &str,
    keeps_the_row_of_its_component: &str,
    (before, after): (&str, &str),
) -> Shipped {
    let frame = definition_of("row-of-the-settings");
    assert_eq!(frame.matches(before).count(), 1, "`{before}` in {frame}");
    let frame = frame.replace(before, after);
    let row = definition_of(function).replacen(function, "own-one", 1);
    let own = format!("{frame}\n\n{row}").replace("row-of-the-settings", "own-frame");
    let of_the_option = "\n    (get setting :name)";
    let shipped = shipped_with(
        ("settings-part.scm", &format!("(({function}{of_the_option}")),
        &format!("(((if {keeps_the_row_of_its_component} {function} own-one){of_the_option}"),
    );
    let text = format!("{own}\n\n{}", text_of(&shipped, "settings-part.scm"));
    shipped.with_the_text("settings-part.scm", &text).unwrap()
}

fn told_of(faults: &[ComponentFault], pair: [&str; 2]) -> Vec<(Appearance, Option<Property>)> {
    let told = faults.iter().filter_map(|fault| {
        let ComponentFault::AnotherInTheSlot {
            examples,
            appearance,
            property,
        } = fault
        else {
            panic!("{fault}");
        };
        (*examples == pair).then_some((*appearance, *property))
    });
    told.collect()
}

fn assert_told_of_the_rows(shipped: &Shipped, property: Property) {
    let faults = faults(&committed(), shipped);

    let told = told_of(&faults, ROWS_OF_THE_LIST);
    let wanted = [Appearance::Light, Appearance::Dark];
    assert_eq!(
        told,
        wanted.map(|appearance| (appearance, Some(property))),
        "{property:?}"
    );
}

#[test]
fn each_committed_component_in_a_slot_is_that_of_its_example() {
    let catalogue = committed();

    let held = catalogue.pieces().into_iter().flat_map(|(_, piece)| {
        let slots = piece.slots().iter();
        slots.map(|slot| slot.holds.items().len())
    });

    assert_eq!(held.sum::<usize>(), 18);
    assert_eq!(faults(&catalogue, &shipped()), []);
}

#[test]
fn a_list_that_draws_the_same_rows_by_itself_has_no_fault() {
    let shipped = list_with_rows_of_its_own("own-one tab", "own-one tab");

    assert_eq!(faults(&committed(), &shipped), []);
}

#[test]
fn a_list_that_draws_other_rows_by_itself_is_named_with_the_row() {
    for (before, after, property) in [
        (
            ":size (get sizes :text-name)",
            ":size (get sizes :text-small)",
            Property::Size,
        ),
        (
            ":weight (name-weight shown)",
            ":weight (name-weight #t)",
            Property::Weight,
        ),
        (
            ":height (get sizes :size-row)",
            ":height (get sizes :size-control)",
            Property::Height,
        ),
        (
            ":radius (get sizes :radius-control)",
            ":radius (get sizes :spacing-control)",
            Property::Radius,
        ),
        (
            ":background (background-of shown look)",
            ":background (background-of #t look)",
            Property::Background,
        ),
        (
            "\n           (get tab :place)",
            "\n           (get tab :name)",
            Property::Text,
        ),
        (
            ":gap (get sizes :spacing-lines)",
            ":gap (get sizes :spacing-in-row)",
            Property::Gap,
        ),
        ("(mark-of state", "(mark-of :done", Property::Kind),
        (
            ":color (color-of-state state look)",
            ":color (get look :color-text-primary)",
            Property::Color,
        ),
        (
            ":label (string-join (cons (get tab :name) place-and-state) \", \")",
            ":label (get tab :name)",
            Property::Label,
        ),
        (
            ":on-click (list 'select-tab id)",
            ":on-click (list 'rename-tab id)",
            Property::OnClick,
        ),
        (
            "\n     :on-double-click (list 'rename-tab id)",
            "",
            Property::OnDoubleClick,
        ),
        (
            "\n     :on-secondary-click (list 'open-tab-menu id)",
            "",
            Property::OnSecondaryClick,
        ),
        ("\n     :moves-tab id", "", Property::MovesTab),
    ] {
        assert_told_of_the_rows(&list_with_rows_of_its_own(before, after), property);
    }
}

#[test]
fn a_list_whose_rows_differ_in_any_other_property_is_named_with_the_row() {
    let place_in_the_row = ":moves-tab id";
    let place_in_the_name = ":weight (name-weight shown)";
    for (before, after, property) in [
        (
            place_in_the_row,
            ":moves-tab id :width (get sizes :size-list)",
            Property::Width,
        ),
        (":align :center", ":align :start", Property::Align),
        (
            "(hover-background-of shown look)",
            "(hover-background-of #t look)",
            Property::HoverBackground,
        ),
        (
            ":pressed-background (get look :color-background-shown)",
            ":pressed-background (get look :color-background-hover)",
            Property::PressedBackground,
        ),
        (
            place_in_the_row,
            ":moves-tab id :border (get look :color-border-edge)",
            Property::Border,
        ),
        (
            place_in_the_row,
            ":moves-tab id :border-top (get look :color-border-edge)",
            Property::BorderTop,
        ),
        (
            place_in_the_row,
            ":moves-tab id :border-bottom (get look :color-border-edge)",
            Property::BorderBottom,
        ),
        (
            place_in_the_row,
            ":moves-tab id :border-left (get look :color-border-edge)",
            Property::BorderLeft,
        ),
        (
            place_in_the_row,
            ":moves-tab id :border-right (get look :color-border-edge)",
            Property::BorderRight,
        ),
        (":grow 1", ":grow 2", Property::Grow),
        (
            place_in_the_name,
            ":weight (name-weight shown) :font :terminal",
            Property::Font,
        ),
        (
            place_in_the_name,
            ":weight (name-weight shown) :text-align :center",
            Property::TextAlign,
        ),
        ("\n       :name-of id", "", Property::NameOf),
        (
            place_in_the_name,
            ":weight (name-weight shown) :find-field #t",
            Property::FindField,
        ),
    ] {
        assert_told_of_the_rows(&list_with_rows_of_its_own(before, after), property);
    }
}

#[test]
fn a_further_row_of_another_size_is_named_with_the_list() {
    let height = (
        ":height (get sizes :size-row)",
        ":height (get sizes :size-control)",
    );
    let second_line = "
      (text
       :size (get sizes :text-small)
       :color (color-of-state state look)
       (if (memq state states-that-ask)
           (string-join (reverse place-and-state) \" · \")
           (get tab :place)))";
    for (is_the_row_of_the_list, (before, after), property) in [
        (IS_THE_FIRST, height, Property::Height),
        (IS_NOT_THE_LAST, height, Property::Height),
        (
            IS_THE_FIRST,
            (
                ":size (get sizes :text-name)",
                ":size (get sizes :text-small)",
            ),
            Property::Size,
        ),
        (
            IS_THE_FIRST,
            (
                "\n     :align :center",
                "\n     :align :center\n     :width (get sizes :size-list)",
            ),
            Property::Width,
        ),
        (
            IS_THE_FIRST,
            (
                ":padding (get sizes :spacing-row)",
                ":padding (get sizes :spacing-control)",
            ),
            Property::Padding,
        ),
        (
            IS_THE_FIRST,
            (
                ":gap (get sizes :spacing-in-row)",
                ":gap (get sizes :spacing-control)",
            ),
            Property::Gap,
        ),
        (
            IS_THE_FIRST,
            (
                ":radius (get sizes :radius-control)",
                ":radius (get sizes :spacing-control)",
            ),
            Property::Radius,
        ),
        (IS_THE_FIRST, (second_line, ""), Property::Children),
    ] {
        let row_of_its_own = CALL_OF_A_ROW.replace("row-of", "own-one");
        let shipped = changed(
            list_with_rows_of_its_own(before, after),
            ("agent-list.scm", &row_of_its_own),
            &format!("(if {is_the_row_of_the_list} {CALL_OF_A_ROW} {row_of_its_own})"),
        );

        let faults = faults(&committed(), &shipped);

        let wanted = [Appearance::Light, Appearance::Dark].map(|appearance| {
            ComponentFault::FurtherOneOfAnotherSize {
                example: "에이전트 목록/탭 여럿".to_owned(),
                appearance,
                property,
            }
        });
        assert_eq!(faults, wanted, "{is_the_row_of_the_list}: {after}");
    }
}

#[test]
fn a_further_row_of_the_settings_of_another_size_is_named() {
    for (function, keeps_the_row, change, property) in [
        (
            "row-of-setting",
            "(eq? (get setting :option) :start-agents)",
            ANOTHER_HEIGHT,
            Property::Height,
        ),
        (
            "row-that-opens",
            "(eq? (get setting :option) :new-tab-folder)",
            ANOTHER_HEIGHT,
            Property::Height,
        ),
        (
            "row-of-setting",
            IS_OF_THE_FIRST_GROUP,
            ANOTHER_GAP,
            Property::Gap,
        ),
        (
            "row-that-opens",
            IS_OF_THE_FIRST_GROUP,
            ANOTHER_GAP,
            Property::Gap,
        ),
    ] {
        let shipped = settings_with_rows_of_their_own(function, keeps_the_row, change);

        let faults = faults(&committed(), &shipped);

        let wanted = [Appearance::Light, Appearance::Dark].map(|appearance| {
            ComponentFault::FurtherOneOfAnotherSize {
                example: "설정 화면/고를 수 있음".to_owned(),
                appearance,
                property,
            }
        });
        assert_eq!(faults, wanted, "{function} {keeps_the_row}");
    }
}

fn with_a_line_of_its_own(call: &str) -> Shipped {
    let own_call = call.replace("line-of-list", "own-one");
    with_a_function_of_its_own(
        ("agent-list.scm", call),
        ("line-of-list", &own_call),
        (":spacing-row)", ":spacing-control)"),
    )
}

fn with_a_padding_of_its_own(
    (file, call): (&str, &str),
    (function, own_call): (&str, &str),
    first_property: &str,
) -> Shipped {
    let after = format!("{A_PADDING_OF_ITS_OWN}{first_property}");
    with_a_function_of_its_own((file, call), (function, own_call), (first_property, &after))
}

#[test]
fn each_pair_of_the_list_and_of_the_first_start_is_compared() {
    let small_button = "((small-button \"▾\" \"다른 폴더에서 새 탭 열기\" 'open-folders) look)";
    let in_the_first_start = |call: &str, own: (&str, &str), first_property: &str| {
        with_a_padding_of_its_own(("first-start.scm", call), own, first_property)
    };
    for (shipped, pair) in [
        (
            with_a_line_of_its_own("((line-of-list \"+\" \"새 탭\" 'new-tab) #f look)"),
            ["에이전트 목록/탭 없음", "목록의 단추/새 탭"],
        ),
        (
            with_a_padding_of_its_own(
                ("agent-list.scm", small_button),
                (
                    "small-button",
                    &small_button.replace("small-button", "own-one"),
                ),
                ":radius (get sizes :radius-control)",
            ),
            ["에이전트 목록/탭 없음", "작은 단추/다른 폴더"],
        ),
        (
            with_a_line_of_its_own(
                "((line-of-list \"⚙︎\" \"설정\" 'open-settings) (get view :settings) look)",
            ),
            ["에이전트 목록/탭 없음", "목록의 단추/설정"],
        ),
        (
            in_the_first_start(
                "(row-of-folder folder (string=? folder chosen) look)",
                (
                    "row-among-folders",
                    "((own-one (string=? folder chosen) look)
              (name-of-folder folder)
              folder
              (list 'choose-start-folder folder))",
                ),
                ":label (accessible-name-of-chosen",
            ),
            ["처음 화면/쓰던 폴더", "폴더의 줄/고른 폴더"],
        ),
        (
            in_the_first_start(
                "(row-of-other-folders look)",
                (
                    "row-among-folders",
                    "((own-one #f look) \"다른 폴더 고르기…\" \"\" (list 'choose-other-start-folder))",
                ),
                ":label (accessible-name-of-chosen",
            ),
            ["처음 화면/쓰던 폴더", "폴더의 줄/다른 폴더 고르기"],
        ),
        (
            in_the_first_start(
                "(main-button \"시작\" 'start-in-chosen-folder look)",
                (
                    "main-button",
                    "(own-one \"시작\" 'start-in-chosen-folder look)",
                ),
                ":radius (get sizes :radius-group)",
            ),
            ["처음 화면/쓰던 폴더", "으뜸 단추/시작"],
        ),
    ] {
        assert_told_of_the_pair(&shipped, pair);
    }
}

fn assert_told_of_the_pair(shipped: &Shipped, pair: [&str; 2]) {
    let faults = faults(&committed(), shipped);

    let told = told_of(&faults, pair).into_iter();
    let appearances: Vec<Appearance> = told.map(|(appearance, _)| appearance).collect();
    assert_eq!(
        appearances,
        [Appearance::Light, Appearance::Dark],
        "{pair:?}"
    );
}

#[test]
fn each_other_pair_is_compared() {
    let another_padding = (":spacing-control", ":spacing-row");
    let in_the_settings = |call: &str, own: (&str, &str), change: (&str, &str)| {
        with_a_function_of_its_own(("settings-part.scm", call), own, change)
    };
    let mark = ("components.scm", "(mark-of state name-of-state look)");
    for (shipped, pair) in [
        (
            shipped_with(mark, CALL_OF_THE_BUTTON),
            ["목록의 줄/오류", "상태의 표시/오류"],
        ),
        (
            with_a_function_of_its_own(
                ("tab-bar.scm", CALL_OF_THE_BUTTON),
                ("button-of", "(own-one \"새 탭\" 'new-tab look)"),
                another_padding,
            ),
            ["탭 줄/탭 셋", "단추/새 탭"],
        ),
        (
            in_the_settings(
                "(choice-of-setting",
                ("choice-of-setting", "(own-one"),
                (":radius-choice", ":radius-control"),
            ),
            ["설정의 줄/여럿 중 하나", "고르는 칸/고른 것"],
        ),
        (
            in_the_settings(
                "(switch-of-setting",
                ("switch-of-setting", "(own-one"),
                (":radius-switch", ":radius-control"),
            ),
            ["설정의 줄/켜고 끔", "스위치/켬"],
        ),
        (
            in_the_settings(
                "(steps-of-size",
                ("steps-of-size", "(own-one"),
                (
                    ":width (get sizes :size-number)",
                    ":width (get sizes :size-number) :radius (get sizes :radius-choice)",
                ),
            ),
            ["설정의 줄/올리고 내림", "크기 조절/14"],
        ),
        (
            in_the_settings(
                "(small-button",
                ("small-button", "(own-one"),
                (":radius-control", ":radius-choice"),
            ),
            ["설정 화면/고를 수 있음", "작은 단추/닫기"],
        ),
        (
            in_the_settings(
                "(sample-of-terminal",
                ("sample-of-terminal", "(own-one"),
                (":spacing-sample", ":spacing-setting"),
            ),
            ["설정 화면/고를 수 있음", "터미널 견본/빈 자리"],
        ),
        (
            settings_with_rows_of_their_own("row-that-opens", NO_ROW, ANOTHER_ALIGNMENT),
            ["설정 화면/고를 수 있음", "여는 줄/시작 폴더"],
        ),
        (
            settings_with_rows_of_their_own("row-of-setting", NO_ROW, ANOTHER_ALIGNMENT),
            ["설정 화면/고를 수 있음", "설정의 줄/여럿 중 하나"],
        ),
        (
            with_a_function_of_its_own(
                ("command-palette.scm", "(row-of-command command look)"),
                ("row-of-command", "(own-one command look)"),
                (":spacing-list)", ":spacing-control)"),
            ),
            ["명령 찾기/모든 명령", "명령의 줄/고른 명령"],
        ),
        (
            shipped_with(("window.scm", LIST_IN_THE_WINDOW), LIST_WITHOUT_ITS_LINES),
            ["창/탭 여럿", "에이전트 목록/탭 여럿"],
        ),
    ] {
        assert_told_of_the_pair(&shipped, pair);
    }
}

#[test]
fn a_difference_in_one_appearance_alone_is_named_with_it() {
    for (colors, appearance) in [
        ("light-colors", Appearance::Light),
        ("dark-colors", Appearance::Dark),
    ] {
        let color = format!(
            ":color (get look (if (eq? look {colors}) :color-text-quiet :color-text-primary))"
        );
        let shipped = list_with_rows_of_its_own(":color (get look :color-text-primary)", &color);

        let faults = faults(&committed(), &shipped);

        assert_eq!(
            faults,
            [ComponentFault::AnotherInTheSlot {
                examples: ROWS_OF_THE_LIST.map(str::to_owned),
                appearance,
                property: Some(Property::Color),
            }]
        );
    }
}

#[test]
fn a_component_that_is_not_in_its_place_is_named() {
    let shipped = changed(
        shipped(),
        ("window.scm", LIST_IN_THE_WINDOW),
        "(column :width (get sizes :size-list))",
    );

    let faults = faults(&committed(), &shipped);

    let told = told_of(&faults, ["창/탭 여럿", "에이전트 목록/탭 여럿"]);
    assert_eq!(told.len(), 2, "{faults:#?}");
}

#[test]
fn a_slot_of_a_proposed_entry_needs_no_pair() {
    let slot = r#"{ "name": "end", "holds": ["C-3"], "allows": ["R-5"] }"#;
    let with_a_proposed_entry = catalogue_after(|catalogue| {
        catalogue.set("components/C-1/standing", r#""proposed""#);
        let slots = catalogue.at("components/C-1/structure/slots").items();
        slots.push(Json::read(slot));
    });

    let faults = faults(&with_a_proposed_entry, &shipped());

    assert_eq!(faults, Vec::<ComponentFault>::new());
}

#[test]
fn a_slot_without_a_pair_is_named_with_its_entry() {
    let slot = r#"{ "name": "end", "holds": ["C-3"], "allows": ["R-5"] }"#;
    let with_a_slot = catalogue_after(|catalogue| {
        let slots = catalogue.at("components/C-1/structure/slots").items();
        slots.push(Json::read(slot));
    });
    let with_another_component = catalogue_after(|catalogue| {
        catalogue.set("components/C-1/structure/slots/mark/holds", r#"["C-3"]"#);
    });

    for (catalogue, slot) in [(with_a_slot, "end"), (with_another_component, "mark")] {
        let faults = faults(&catalogue, &shipped()).into_iter();
        let told: Vec<String> = faults.map(|fault| fault.to_string()).collect();

        assert_eq!(
            told,
            [format!(
                "C-1 (Row of the list): no example is compared for the slot `{slot}`"
            )]
        );
    }
}
