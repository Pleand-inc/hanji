#![cfg(test)]

use hanji_app::update::Wanted;

#[test]
fn a_wrong_call_ends_with_2_and_tells_how_the_command_is_called() {
    for words in [
        ["now"].as_slice(),
        &["0.8"],
        &["0.8.0.1"],
        &["v0.8.0"],
        &["+1.0.0"],
        &["0.8.0", "0.9.0"],
        &["--from"],
        &["0.8.0", "--from", "release"],
    ] {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        let output = Wanted::with(&words).unwrap_err();
        assert_eq!(output.status, 2, "{words:?}");
        assert!(output.out.is_empty(), "{words:?}");
        assert!(
            output
                .errors
                .ends_with("\nhanji update [<version>]\nhanji update --from <folder>\n"),
            "{words:?}: {}",
            output.errors
        );
    }
}
