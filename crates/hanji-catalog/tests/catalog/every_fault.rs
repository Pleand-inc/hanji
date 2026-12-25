#![cfg(test)]

use crate::world::faults_after;

#[test]
fn two_faults_in_one_catalogue_are_both_returned() {
    let without_the_name = faults_after(|catalogue| {
        catalogue.take_out("components/C-2/koreanName");
        catalogue.set("components/C-3/use/0/points", r#"["C-12"]"#);
    });

    assert_eq!(
        without_the_name,
        [
            "C-2 (Mark of a state): the key `koreanName` is missing",
            "C-3 (Button): a sentence points to C-12, which is no entry",
        ]
    );
}
