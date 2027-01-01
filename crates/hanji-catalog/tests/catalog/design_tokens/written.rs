#![cfg(test)]

use hanji_catalog::tokens::fault::TokenFault;
use hanji_catalog::tokens::written::{TableName, WrittenTokens, WrittenValue};

use crate::world::{shipped, shipped_with, shipped_with_more};

const ROW: &str = ":size-row 46";
const DONE_IN_THE_LIGHT: &str = "\n   :color-text-done \"#1b642a\"";
const DONE_IN_THE_DARK: &str = "\n   :color-text-done \"#7fd08a\"";

fn faults_with(before: &str, after: &str) -> Vec<String> {
    let shipped = shipped_with(("tokens.scm", before), after);
    let faults = WrittenTokens::of(&shipped).unwrap().faults().into_iter();
    faults.map(|fault| fault.to_string()).collect()
}

#[test]
fn the_committed_file_holds_three_tables_of_written_values() {
    let written = WrittenTokens::of(&shipped()).unwrap();

    assert_eq!(written.faults(), []);
    for table in TableName::ALL {
        let tokens = written.all.iter().filter(|token| token.table == table);
        let colors = tokens.clone().filter(|token| {
            let value = token.value.unwrap();
            matches!(value, WrittenValue::Color(_))
        });
        let (count, count_of_colors) = (tokens.count(), colors.count());
        let wanted = if table == TableName::Sizes {
            (42, 0)
        } else {
            (21, 21)
        };
        assert_eq!((count, count_of_colors), wanted, "{table:?}");
    }
    let percentages = written.all.iter();
    let percentages =
        percentages.filter(|token| matches!(token.value, Some(WrittenValue::Percent(_))));
    assert_eq!(percentages.count(), 1);
}

#[test]
fn a_computed_value_is_named_with_its_line() {
    for computed in [
        "(+ 24 6)",
        "(percent 30)",
        "'(points 30)",
        "'(percent text-small)",
        "text-small",
    ] {
        let faults = faults_with(ROW, &format!(":size-row {computed}"));

        assert_eq!(
            faults,
            ["tokens.scm:59:14: the value of `size-row` is not written"]
        );
    }

    let copied = "\n   :color-text-done (get light-colors :color-text-done)";
    assert_eq!(
        faults_with(DONE_IN_THE_DARK, copied),
        ["tokens.scm:31:21: the value of `color-text-done` is not written"]
    );
}

#[test]
fn a_value_of_another_table_is_named_with_its_line() {
    let color_among_the_sizes = faults_with(ROW, ":size-row \"#ffffff\"");
    let size_among_the_colors = faults_with(DONE_IN_THE_LIGHT, "\n   :color-text-done 12");

    assert_eq!(
        color_among_the_sizes,
        ["tokens.scm:59:14: the value of `size-row` is none of its table"]
    );
    assert_eq!(
        size_among_the_colors,
        ["tokens.scm:7:21: the value of `color-text-done` is none of its table"]
    );
}

#[test]
fn a_name_in_one_table_of_colors_alone_is_named() {
    for color in [DONE_IN_THE_LIGHT, DONE_IN_THE_DARK] {
        assert_eq!(
            faults_with(color, ""),
            ["one table of colours alone holds `color-text-done`"]
        );
    }
}

#[test]
fn a_form_beside_the_three_tables_is_named_with_its_place() {
    for form in [
        "(define more (table :size-other 6))",
        "(define sizes 6)",
        "(list 1 2 3)",
    ] {
        let shipped = shipped_with_more("tokens.scm", form);

        let faults = WrittenTokens::of(&shipped).unwrap().faults();

        let [TokenFault::OutsideTheTables(place)] = faults.as_slice() else {
            panic!("{faults:?}");
        };
        assert_eq!((place.file.as_str(), place.line), ("tokens.scm", 94));
    }
}

#[test]
fn a_missing_table_is_named() {
    for table in TableName::ALL {
        let faults = faults_with(&format!("(define {}", table.word()), "(define others");

        assert!(
            faults.contains(&format!("`tokens.scm` holds no table `{}`", table.word())),
            "{faults:#?}"
        );
    }
}
