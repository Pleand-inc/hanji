#![cfg(test)]

use crate::json::Json;
use crate::world::{assert_told, faults_after, faults_with};

#[test]
fn a_number_of_another_form_is_named_with_its_entry() {
    for number in ["C-01", "C-0", "c-2", "C2", "P-1", "C-", "C-1a"] {
        let faults = faults_with("components/C-3/number", &format!("\"{number}\""));

        assert_told(
            &faults,
            &format!("{number} (Button): its number is none of its list"),
        );
    }
}

#[test]
fn the_number_of_a_token_is_t_and_its_name() {
    let faults = faults_after(|catalogue| {
        let tokens = catalogue.at("components/C-3/structure/tokens").items();
        tokens.push(Json::Text("T-size-row".to_owned()));
    });

    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn two_entries_with_one_number_are_named_with_it() {
    let components = faults_with("components/C-3/number", r#""C-2""#);
    let tokens = faults_after(|catalogue| {
        let row = catalogue.at("tokens/size-row").clone();
        catalogue.at("tokens").items().push(row);
    });

    assert_told(
        &components,
        "C-2 (Mark of a state) and C-2 (Button) have the number `C-2`",
    );
    assert_eq!(
        tokens,
        ["T-size-row (size-row) and T-size-row (size-row) have the number `T-size-row`"]
    );
}
