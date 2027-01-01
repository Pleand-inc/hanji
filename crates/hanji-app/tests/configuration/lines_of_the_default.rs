#![cfg(test)]

use hanji_configuration::layers::Layers;
use hanji_configuration::lines::writing::lines_of_the_default;
use hanji_configuration::loaded::layers_of;
use hanji_configuration::pipe::told::Appearance;
use hanji_configuration::shipped::{ClaudeCommands, Shipped};

use crate::drawing::shipped_by_hanji;
use crate::what_each_system_has::{OF_MACOS, OF_WINDOWS, shipped_with_the_file};
use crate::world::{claude, language, read_of_the_user};

const TOKENS: [&str; 5] = ["color-", "text-", "size-", "spacing-", "radius-"];

fn lines_of(shipped: &Shipped) -> Vec<String> {
    lines_of_the_default((&language(), shipped)).unwrap()
}

fn layers_with(files: &[(&str, &str)], shipped: &Shipped) -> Layers {
    let read = read_of_the_user(files);
    layers_of(read, (&language(), shipped), &mut Vec::new()).unwrap()
}

fn is_drawn_as(layers: [&mut Layers; 2], (name, appearance): (&str, Appearance)) -> bool {
    let [one, other] = layers.map(|layers| {
        let built = layers.build_the_example((name, appearance), &mut Vec::new());
        built.unwrap().unwrap()
    });
    one == other
}

#[test]
fn there_is_a_line_for_each_option_token_colour_and_default_key() {
    let shipped = shipped_with_the_file(OF_MACOS);

    let lines = lines_of(&shipped);

    let names = |start: &str| {
        let names = lines.iter().filter_map(|line| line.strip_prefix(start));
        names.map(str::to_owned).collect::<Vec<_>>()
    };
    let is_a_token = |name: &&String| TOKENS.iter().any(|start| name.starts_with(start));
    let set = names("set ");
    let tokens = set.iter().filter(is_a_token).count();
    let colors = names("set terminal-").len();
    let keys = layers_with(&[], &shipped)
        .default
        .definitions
        .bindings
        .len();
    assert_eq!((set.len() - tokens - colors, tokens, colors), (19, 66, 23));
    assert_eq!(names("bind ").len(), keys);
    assert_eq!(names("bind global:"), [""; 0]);
    assert_eq!(lines.len(), 108 + keys);
    for line in [
        "set start-maximised off",
        "set font-size 14",
        "set window-padding-x 8",
        "set bright-bold off",
        "set quick-terminal-position top",
        "set quick-terminal-size 40%",
        "set quick-terminal-autohide on",
        "set relay off",
        "set color-background-raised #f6f6f8 #222226",
        "set color-background-shown #cfcfd8 #3f3f46",
        "set size-drawer 40%",
        "set terminal-bold off",
        "set terminal-cursor-text off",
        "set terminal-selection-text off",
        "set terminal-color-1 #c23621",
        "set cursor-shape block",
        "set font-families Menlo \"Apple SD Gothic Neo\"",
        "bind cmd+t new-tab",
        "bind cmd+1 select-tab-at 1",
    ] {
        assert!(lines.iter().any(|held| held == line), "{line}: {lines:#?}");
    }
}

#[test]
fn the_two_systems_differ_in_the_families_and_in_the_key_of_the_palette() {
    let is_of_one_system = |line: &String| {
        line.starts_with("set font-families") || line.ends_with(" open-command-palette")
    };
    let of_each = [OF_MACOS, OF_WINDOWS].map(|file| {
        let lines = lines_of(&shipped_with_the_file(file)).into_iter();
        lines.partition::<Vec<_>, _>(is_of_one_system)
    });

    let [(of_macos_alone, of_macos), (of_windows_alone, of_windows)] = of_each;
    assert_eq!(of_windows, of_macos);
    let families = "set font-families Menlo \"Apple SD Gothic Neo\"";
    let keys = ["cmd+shift+p", "cmd+p"].map(|key| format!("bind {key} open-command-palette"));
    assert_eq!(of_macos_alone, [families, keys[0].as_str()]);
    assert_eq!(of_windows_alone, [keys[1].as_str()]);
}

#[test]
fn the_lines_change_nothing_of_the_default_configuration() {
    let shipped = shipped_by_hanji();
    let text = lines_of(&shipped).join("\n");
    let mut default = layers_with(&[], &shipped);

    let mut layers = layers_with(&[("hanjirc", &text)], &shipped);

    assert_eq!(
        layers.lines.left_out().collect::<Vec<_>>(),
        Vec::<&_>::new()
    );
    assert_eq!(layers.lines.applied().count(), text.lines().count());
    assert_eq!(layers.options, default.options);
    assert_eq!(layers.keys_for_the_window(), default.keys_for_the_window());
    for binding in &default.default.definitions.bindings {
        assert_eq!(layers.order_of(binding.key), default.order_of(binding.key));
    }
    let examples = default.examples();
    assert_ne!(examples.len(), 0);
    assert_eq!(layers.examples(), examples);
    for example in examples {
        for appearance in [Appearance::Light, Appearance::Dark] {
            let drawn = (example.name.as_str(), appearance);
            assert!(is_drawn_as([&mut layers, &mut default], drawn), "{drawn:?}");
        }
    }
}

#[test]
fn a_command_with_quotes_backslashes_and_awkward_words_is_written_so_that_it_is_read_back() {
    let words = [
        "claude", "", "off", "15", "-2.5", "a b", "a\tb", "\"", "\\", "a \\ b", "#",
    ];
    let shipped = Shipped {
        claude: ClaudeCommands {
            start: words.map(str::to_owned).into(),
            resume: vec!["off".to_owned()],
        },
        ..Shipped::with_the_default(claude())
    };
    let text = lines_of(&shipped).join("\n");
    let default = layers_with(&[], &shipped);

    let layers = layers_with(&[("hanjirc", &text)], &shipped);

    assert_eq!(
        layers.lines.left_out().collect::<Vec<_>>(),
        Vec::<&_>::new()
    );
    assert_eq!(layers.options, default.options);
}
