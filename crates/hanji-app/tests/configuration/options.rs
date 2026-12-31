#![cfg(test)]

use hanji_configuration::color::color_in;
use hanji_configuration::description::CursorShape;
use hanji_configuration::layers::Layers;
use hanji_configuration::options::{OptionKey, StartAgents};
use hanji_configuration::pipe::shape::Color;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::quick_terminal::{Edge, PlaceAtAnEdge, QuickTerminalOptions};
use hanji_configuration::request::{FolderSource, TabRequest};
use hanji_configuration::terminal::colors::{Colors, Rgb};
use hanji_lisp::Kind;
use hanji_protocol::tabs::Command;

use crate::world::{World, claude, failure_of, fault_of, node_of, text, works};

#[cfg(windows)]
const ABSOLUTE_FOLDER: &str = r"C:\work";
#[cfg(not(windows))]
const ABSOLUTE_FOLDER: &str = "/usr/share";

fn command(words: &[&str]) -> Command {
    Command {
        program: words[0].to_owned(),
        arguments: words[1..].iter().map(|word| (*word).to_owned()).collect(),
    }
}

fn shipped(words: &[String]) -> Command {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    command(&words)
}

fn new_tab_with(options: &str) -> TabRequest {
    let mut world = World::with(&format!("(set-options! {options})"));
    world.run("new-tab");
    world.requests().remove(0)
}

fn layers_with(options: &str) -> Box<Layers> {
    works(&format!("(set-options! {options})")).layers
}

fn colors_with(options: &str, appearance: Appearance) -> Colors {
    let description = layers_with(options).options.description();
    *description.appearances.of(appearance)
}

#[test]
fn a_new_tab_has_the_folder_and_the_command_of_the_options() {
    assert_eq!(
        new_tab_with(":new-tab-folder \"~/work\" :new-tab-command '(\"claude\")"),
        TabRequest::Open {
            folder: "~/work".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: command(&["claude"]),
            resume: None,
        }
    );
}

#[test]
fn the_commands_for_claude_code_are_set_by_their_names() {
    let request = new_tab_with(
        ":new-tab-command (claude-command) :new-tab-resume-command (claude-resume-command)",
    );

    assert_eq!(
        request,
        TabRequest::Open {
            folder: "~/".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: shipped(&claude().start),
            resume: Some(shipped(&claude().resume)),
        }
    );
}

#[test]
fn a_property_that_does_not_exist_fails_at_its_name() {
    let failure = failure_of("(set-options! :font-sise 14)");

    assert_eq!((failure.place.line, failure.place.column), (1, 15));
}

#[test]
fn a_word_that_is_not_among_those_of_the_option_fails_with_them() {
    let failure = failure_of("(set-options! :start-agents #t)");

    assert_eq!((failure.place.line, failure.place.column), (1, 29));
    for word in [":when-shown", ":at-once"] {
        assert!(failure.expected.contains(word), "{failure}");
    }
}

#[test]
fn a_command_that_is_one_string_is_shown_as_a_list() {
    let failure = failure_of("(set-options! :new-tab-command \"claude --resume\")");

    assert!(failure.expected.contains("a list of strings"), "{failure}");
    assert!(
        failure.expected.contains("'(\"claude\" \"--resume\")"),
        "{failure}"
    );
}

#[test]
fn a_command_takes_as_many_arguments_as_the_holder_takes() {
    let with_arguments = |count: usize| format!("'(\"claude\" {})", "\"a\" ".repeat(count));
    for option in [":new-tab-command", ":new-tab-resume-command"] {
        let options = layers_with(&format!("{option} {}", with_arguments(1_024))).options;
        let resumes = options.new_tab_resume_command.and_then(|it| it.command());
        let taken = resumes.or(options.new_tab_command).unwrap();
        assert_eq!(taken.arguments.len(), 1_024);

        let failure = failure_of(&format!(
            "(set-options! {option} {})",
            with_arguments(1_025)
        ));

        assert_eq!(failure.kind, Kind::Value);
        assert!(
            failure.expected.contains("at most 1,024 arguments"),
            "{failure}"
        );
        let after_the_name = 16 + option.len();
        assert_eq!(
            failure.place.column,
            u32::try_from(after_the_name).unwrap(),
            "{option}"
        );
    }
}

#[test]
fn a_tab_with_more_arguments_than_the_holder_takes_is_not_asked_for() {
    let too_many = "\"a\" ".repeat(1_025);
    let mut world =
        World::with_the_command(&format!("(open-tab :command '(\"claude\" {too_many}))"));

    world.run("go");

    assert_eq!(world.requests(), []);
    assert!(world.failure().contains("at most 1,024 arguments"));
}

#[test]
fn each_other_option_refuses_a_value_that_it_does_not_take() {
    let palette = "\"#000000\" ".repeat(15);
    let colors = format!(":dark-colors (table :palette (list {palette}))");
    let cases = [
        (":new-tab-folder \"work\"", "one that starts with `~"),
        (":new-tab-resume-command \"claude\"", "a list of strings"),
        (":start-maximised 1", "#t or #f"),
        (":notifications :done", "#t or #f"),
        (":font-families \"Menlo\"", "a list of strings"),
        (":font-size 5", "6 to 72"),
        (":window-padding-x -1", "0 to 100"),
        (":window-padding-x \"8\"", "0 to 100"),
        (":bright-bold 1", "#t or #f"),
        (":light-colors (table :text \"#000000\")", ":foreground"),
        (colors.as_str(), "a list of 16 colours"),
        (":opacity 0.1", "0.2 to 1"),
        (":cursor-shape :box", ":underline"),
        (":cursor-blink 1", "#t or #f"),
        (":copy-on-select 1", "#t or #f"),
        (":option-key :meta", ":characters"),
        (":quick-terminal-position :center", ":bottom"),
        (":quick-terminal-size 9", "10 to 100"),
        (":quick-terminal-size 101", "10 to 100"),
        (":quick-terminal-autohide 1", "#t or #f"),
        (":relay :off", "the name of a host"),
        (":relay #t", "or #f for none"),
    ];
    for (option, expected) in cases {
        let failure = failure_of(&format!("(set-options! {option})"));

        assert!(failure.expected.contains(expected), "{option}: {failure}");
        let after_the_name = 16 + option.find(' ').unwrap();
        assert_eq!(
            failure.place.column,
            u32::try_from(after_the_name).unwrap(),
            "{option}"
        );
    }
}

#[test]
fn the_size_the_margin_and_the_opacity_take_each_end_of_their_range() {
    for size in [6.0, 72.0] {
        let layers = layers_with(&format!(":font-size {size}"));
        assert_eq!(layers.options.description().fonts.size, Some(size));
    }
    for margin in ["0", "100"] {
        let layers = layers_with(&format!(":window-padding-x {margin}"));
        let description = layers.options.description();
        assert_eq!(description.margin_of_a_terminal.to_string(), margin);
    }
    for opacity in ["0.2", "1"] {
        let layers = layers_with(&format!(":opacity {opacity}"));
        let description = layers.options.description();
        assert_eq!(description.appearances.opacity.to_string(), opacity);
    }
    for (option, expected) in [
        (":font-size 73", "6 to 72"),
        (":window-padding-x 101", "0 to 100"),
        (":opacity 1.1", "0.2 to 1"),
    ] {
        let failure = failure_of(&format!("(set-options! {option})"));
        assert!(failure.expected.contains(expected), "{option}: {failure}");
    }
}

#[test]
fn a_new_tab_has_an_absolute_folder_and_the_resume_command_of_the_user() {
    let of_codex = format!(":new-tab-folder {ABSOLUTE_FOLDER:?} :new-tab-command '(\"codex\")");
    let request = |resume: Option<Command>| TabRequest::Open {
        folder: ABSOLUTE_FOLDER.to_owned(),
        folder_source: FolderSource::TheConfiguration,
        start: command(&["codex"]),
        resume,
    };

    assert_eq!(
        new_tab_with(&format!(
            "{of_codex} :new-tab-resume-command '(\"codex\" \"resume\" \"{{session}}\")"
        )),
        request(Some(command(&["codex", "resume", "{session}"])))
    );
    assert_eq!(
        new_tab_with(&format!("{of_codex} :new-tab-resume-command #f")),
        request(None)
    );
}

#[test]
fn a_command_opens_a_tab_in_the_absolute_folder_that_it_names() {
    let world = World::after(&format!(
        "(open-tab :folder {ABSOLUTE_FOLDER:?} :command '(\"codex\"))"
    ));

    assert_eq!(
        world.requests(),
        [TabRequest::Open {
            folder: ABSOLUTE_FOLDER.to_owned(),
            folder_source: FolderSource::TheCall,
            start: command(&["codex"]),
            resume: None,
        }]
    );
}

#[test]
fn the_time_when_the_agents_start_is_an_option() {
    for (word, expected) in [
        (":when-shown", StartAgents::WhenShown),
        (":at-once", StartAgents::AtOnce),
    ] {
        let layers = layers_with(&format!(":start-agents {word}"));

        assert_eq!(layers.options.start_agents, Some(expected));
    }
}

#[test]
fn the_look_of_the_terminals_is_that_of_the_options() {
    let palette = "\"#0a0b0c\" ".repeat(16);
    let description = layers_with(&format!(
        ":font-families '(\"Hack\" \"Menlo\") :font-size 16 :opacity 0.8
         :light-colors (table :foreground \"#010101\" :background \"#020202\" :cursor \"#030303\"
                              :selection \"#040404\" :bold \"#050505\" :cursor-text \"#060606\"
                              :selection-text \"#070707\" :palette (list {palette}))"
    ))
    .options
    .description();

    assert_eq!(description.fonts.families, ["Hack", "Menlo"]);
    assert_eq!(description.fonts.size, Some(16.0));
    assert_eq!(description.appearances.opacity.to_string(), "0.8");
    assert_eq!(
        description.appearances.light,
        Colors {
            text: Rgb::new(1, 1, 1),
            bold: Some(Rgb::new(5, 5, 5)),
            background: Rgb::new(2, 2, 2),
            cursor: Rgb::new(3, 3, 3),
            cursor_text: Some(Rgb::new(6, 6, 6)),
            selection: Rgb::new(4, 4, 4),
            selection_text: Some(Rgb::new(7, 7, 7)),
            named: [Rgb::new(10, 11, 12); 16],
        }
    );
}

#[test]
fn the_maximised_start_and_the_bright_bold_text_are_on_or_off() {
    for (word, is_on) in [("#t", true), ("#f", false)] {
        let options = layers_with(&format!(":start-maximised {word} :bright-bold {word}")).options;

        assert_eq!(options.start_maximised, Some(is_on));
        assert_eq!(options.description().appearances.bold_is_bright, is_on);
    }
}

const BOLD: Rgb = Rgb::new(0xFF, 0xAA, 0);
const UNDER_THE_CURSOR: Rgb = Rgb::new(0x10, 0x10, 0x10);
const SELECTED: Rgb = Rgb::new(0xFE, 0xFE, 0xFE);

#[test]
fn the_three_colours_that_can_be_left_out_are_those_of_their_appearance() {
    let default = layers_with("").options.description().appearances;

    let three = ":dark-colors (table :bold \"#ffaa00\" :cursor-text \"#101010\"
                                     :selection-text \"#fefefe\")";

    assert_eq!(colors_with(three, Appearance::Light), default.light);
    assert_eq!(
        colors_with(three, Appearance::Dark),
        Colors {
            bold: Some(BOLD),
            cursor_text: Some(UNDER_THE_CURSOR),
            selection_text: Some(SELECTED),
            ..default.dark
        }
    );
}

#[test]
fn each_of_the_three_colours_can_be_set_alone() {
    let default = colors_with("", Appearance::Dark);
    for (entry, wanted) in [
        (
            ":bold \"#ffaa00\"",
            Colors {
                bold: Some(BOLD),
                ..default
            },
        ),
        (
            ":cursor-text \"#101010\"",
            Colors {
                cursor_text: Some(UNDER_THE_CURSOR),
                ..default
            },
        ),
        (
            ":selection-text \"#fefefe\"",
            Colors {
                selection_text: Some(SELECTED),
                ..default
            },
        ),
    ] {
        let options = format!(":dark-colors (table {entry})");
        assert_eq!(colors_with(&options, Appearance::Dark), wanted, "{entry}");
    }
}

#[test]
fn false_gives_the_terminals_none_of_the_three_colours() {
    let none = "(table :bold #f :cursor-text #f :selection-text #f)";
    let layers = layers_with(&format!(":light-colors {none} :dark-colors {none}"));

    let appearances = layers.options.description().appearances;

    assert_eq!(
        appearances,
        layers_with("").options.description().appearances
    );
    for colors in [appearances.light, appearances.dark] {
        assert_eq!(
            [colors.bold, colors.cursor_text, colors.selection_text],
            [None; 3]
        );
    }
}

#[test]
fn the_cursor_the_copy_and_the_option_key_are_set() {
    let options = layers_with(
        ":cursor-shape :bar :cursor-blink #t :copy-on-select #f :option-key :characters",
    )
    .options;

    let cursor = options.description().cursor;
    assert_eq!((cursor.shape, cursor.blinks), (CursorShape::Bar, true));
    assert_eq!(options.copies_on_select, Some(false));
    assert_eq!(options.option_key, Some(OptionKey::Characters));
}

#[test]
fn the_cursor_the_copy_and_the_option_key_take_their_other_values() {
    for (word, shape) in [
        (":block", CursorShape::Block),
        (":underline", CursorShape::Underline),
    ] {
        let options = layers_with(&format!(
            ":cursor-shape {word} :cursor-blink #f :copy-on-select #t :option-key :alt"
        ))
        .options;

        let cursor = options.description().cursor;
        assert_eq!((cursor.shape, cursor.blinks), (shape, false));
        assert_eq!(options.copies_on_select, Some(true));
        assert_eq!(options.option_key, Some(OptionKey::Alt));
    }
}

fn of_the_quick_terminal_with(options: &str) -> QuickTerminalOptions {
    layers_with(options).options.of_the_quick_terminal()
}

#[test]
fn the_options_of_the_quick_terminal_are_set_together() {
    assert_eq!(
        of_the_quick_terminal_with(
            ":quick-terminal-position :bottom :quick-terminal-size 25 :quick-terminal-autohide #f"
        ),
        QuickTerminalOptions {
            place: PlaceAtAnEdge {
                edge: Edge::Bottom,
                percent: 25.0,
            },
            hides_without_the_keyboard: false,
        }
    );
}

#[test]
fn each_other_value_of_the_quick_terminal_leaves_the_rest_of_its_options() {
    let default = of_the_quick_terminal_with("");
    for (word, edge) in [
        (":top", Edge::Top),
        (":left", Edge::Left),
        (":right", Edge::Right),
    ] {
        let place = PlaceAtAnEdge {
            edge,
            ..default.place
        };
        assert_eq!(
            of_the_quick_terminal_with(&format!(":quick-terminal-position {word}")),
            QuickTerminalOptions { place, ..default }
        );
    }
    for percent in [10.0, 33.5, 100.0] {
        let place = PlaceAtAnEdge {
            percent,
            ..default.place
        };
        assert_eq!(
            of_the_quick_terminal_with(&format!(":quick-terminal-size {percent}")),
            QuickTerminalOptions { place, ..default }
        );
    }
    assert_eq!(
        of_the_quick_terminal_with(":quick-terminal-autohide #t"),
        default
    );
}

#[test]
fn an_option_of_the_quick_terminal_stands_beside_another() {
    let options = layers_with(":font-size 16 :quick-terminal-size 25").options;

    assert_eq!(options.font_size, Some(16.0));
    assert_eq!(options.quick_terminal_size, Some(25.0));
}

#[test]
fn a_start_command_of_the_user_alone_has_no_resume_command() {
    assert_eq!(
        new_tab_with(":new-tab-command '(\"codex\")"),
        TabRequest::Open {
            folder: "~/".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: command(&["codex"]),
            resume: None,
        }
    );
}

const BOTH: &str = ":light-colors (table :background \"#aaaaaa\")
                    :dark-colors (table :background \"#222222\")";

#[test]
fn each_appearance_has_its_own_colours() {
    let light = colors_with(BOTH, Appearance::Light);
    let dark = colors_with(BOTH, Appearance::Dark);

    assert_eq!(light.background, Rgb::new(0xAA, 0xAA, 0xAA));
    assert_eq!(dark.background, Rgb::new(0x22, 0x22, 0x22));
}

#[test]
fn a_table_that_is_left_out_keeps_the_default_colours() {
    let dark_alone = ":dark-colors (table :background \"#222222\")";

    assert_eq!(
        colors_with(dark_alone, Appearance::Light),
        colors_with("", Appearance::Light)
    );
}

#[test]
fn an_entry_that_is_left_out_keeps_the_default_colour() {
    let default = colors_with("", Appearance::Dark);

    assert_eq!(default.text, Rgb::new(0xEE, 0xEE, 0xEE));
    assert_eq!(
        colors_with(BOTH, Appearance::Dark),
        Colors {
            background: Rgb::new(0x22, 0x22, 0x22),
            ..default
        }
    );
}

fn assert_gives_the_forms(failure: &hanji_lisp::Failure) {
    for form in ["#rrggbb", "#rrggbbaa"] {
        assert!(failure.expected.contains(form), "{failure}");
    }
}

#[test]
fn a_colour_that_is_none_fails_with_the_two_forms() {
    let failure = failure_of("(set-options! :dark-colors (table :background \"dark\"))");

    assert_gives_the_forms(&failure);
    assert_eq!((failure.place.line, failure.place.column), (1, 47));
}

#[test]
fn a_colour_of_a_palette_that_is_none_fails_at_its_value() {
    let others = "\"#0a0b0c\" ".repeat(14);
    let options = format!(
        "(set-options! :light-colors (table :cursor \"#030303\"
  :palette (list \"#0a0b0c\"
    \"dark\" {others})))"
    );

    let failure = failure_of(&options);

    assert_gives_the_forms(&failure);
    assert_eq!((failure.place.line, failure.place.column), (3, 5));
}

#[test]
fn a_colour_of_a_node_that_is_none_fails_with_the_two_forms() {
    for written in ["#33669", "#33669g"] {
        let failure = fault_of(&format!("\n(row :background \"{written}\")"));

        assert_gives_the_forms(&failure);
        assert_eq!((failure.place.line, failure.place.column), (2, 18));
    }
}

#[test]
fn false_for_a_colour_that_the_terminals_always_have_fails_with_the_two_forms() {
    for entry in [":foreground", ":background", ":cursor", ":selection"] {
        let failure = failure_of(&format!("(set-options! :light-colors (table {entry} #f))"));

        assert_gives_the_forms(&failure);
        assert!(!failure.expected.contains("#f"), "{failure}");
        let after_the_name = 37 + entry.len();
        assert_eq!(
            failure.place.column,
            u32::try_from(after_the_name).unwrap(),
            "{entry}"
        );
    }
}

#[test]
fn a_word_for_a_colour_that_can_be_left_out_fails_with_the_two_forms_and_false() {
    for entry in [":bold", ":cursor-text", ":selection-text"] {
        let failure = failure_of(&format!(
            "(set-options! :light-colors (table {entry} \"dark\"))"
        ));

        assert_gives_the_forms(&failure);
        assert!(failure.expected.contains("#f"), "{failure}");
    }
}

#[test]
fn a_colour_of_a_terminal_that_is_not_opaque_names_the_opacity() {
    for (table, column) in [
        (":dark-colors (table :background \"#00000080\")", 47),
        (":light-colors (table :background \"#ffffff80\")", 48),
        (":dark-colors (table :bold \"#ffaa0080\")", 41),
    ] {
        let failure = failure_of(&format!("(set-options! {table})"));

        assert_eq!(failure.kind, Kind::Value);
        assert_eq!((failure.place.line, failure.place.column), (1, column));
        assert!(failure.to_string().contains("`:opacity`"), "{failure}");
    }
}

#[test]
fn a_colour_of_a_terminal_in_the_long_form_is_taken_when_it_is_opaque() {
    let opaque = ":dark-colors (table :background \"#000000ff\")";

    assert_eq!(
        colors_with(opaque, Appearance::Dark).background,
        Rgb::new(0, 0, 0)
    );
}

#[test]
fn both_forms_of_a_colour_are_drawn() {
    for (written, alpha) in [("#336699", 0xFF), ("#33669980", 0x80)] {
        let color = Color {
            red: 0x33,
            green: 0x66,
            blue: 0x99,
            alpha,
        };

        assert_eq!(color_in(&text(written)).unwrap(), color);
        let node = node_of(&format!("(row :background \"{written}\")"));
        assert_eq!(node.style.background, Some(color));
    }
}
