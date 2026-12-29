#![cfg(test)]

use hanji_configuration::lines::meaning::{Names, ValueOfAToken};
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_configuration::tokens::Tokens;
use hanji_lisp::Data;

use crate::world::names;

fn shipped() -> Shipped {
    Shipped::with_the_default(ClaudeCommands::default())
}

fn text_of_the_tokens(shipped: &Shipped) -> String {
    let mut files = shipped.files.iter();
    let file = files.find(|file| file.name == "tokens.scm");
    file.unwrap().text.clone()
}

#[test]
fn the_program_gives_each_name_with_the_form_and_the_range_that_a_line_may_set() {
    let names_of_the_program = Names::of(&shipped());

    assert_eq!(names_of_the_program, names());
    assert_eq!(names_of_the_program.options.len(), 15);
    assert_eq!(names_of_the_program.tokens.len(), 25);
    assert_eq!(names_of_the_program.colors.len(), 23);
}

#[test]
fn the_tokens_are_written_as_their_file_holds_them() {
    let shipped = shipped();

    let tokens = Tokens::of(&shipped).unwrap();

    assert_eq!(tokens.text(), text_of_the_tokens(&shipped));
}

#[test]
fn a_token_that_is_set_changes_its_own_value_alone() {
    let colors = ValueOfAToken::Colors {
        light: "#d2e3ff".to_owned(),
        dark: "#24344f80".to_owned(),
    };
    let values = [
        ("color-background-shown", colors),
        ("size-row", ValueOfAToken::Number(Data::Decimal(54.5))),
        ("size-drawer", ValueOfAToken::Percentage(Data::Integer(50))),
    ]
    .map(|(name, value)| (name.to_owned(), value));

    let text = text_of_the_tokens(&shipped().with_the_tokens(&values));

    let wanted = text_of_the_tokens(&shipped())
        .replace("shown \"#dcdce2\"", "shown \"#d2e3ff\"")
        .replace("shown \"#3f3f46\"", "shown \"#24344f80\"")
        .replace("size-row 46", "size-row 54.5")
        .replace("(percent 40)", "(percent 50)");
    assert_eq!(text, wanted);
}

#[test]
fn a_configuration_without_tokens_gives_no_token() {
    let shipped = Shipped {
        files: vec![SourceFile {
            name: "init.scm".to_owned(),
            text: String::new(),
        }],
        claude: ClaudeCommands::default(),
    };

    assert_eq!(Names::of(&shipped).tokens, []);
}
