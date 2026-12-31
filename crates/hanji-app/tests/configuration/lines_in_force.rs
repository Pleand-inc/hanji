#![cfg(test)]

use hanji_configuration::definitions::Order;
use hanji_configuration::description::CursorShape;
use hanji_configuration::keys::Combination;
use hanji_configuration::options::{OptionKey, StartAgents};
use hanji_configuration::request::{Effect, TabRequest};
use hanji_configuration::terminal::colors::{Appearances, Colors, Rgb};
use hanji_lisp::{Data, Kind};
use hanji_protocol::tabs::Command;

use crate::world::{World, at, order, text};

const EACH_OPTION: &str = "set new-tab-folder ~/work
set new-tab-command codex
set new-tab-resume-command codex resume {session}
set start-agents at-once
set start-maximised on
set notifications off
set font-families Hack Menlo
set font-size 15
set window-padding-x 12
set bright-bold on
set opacity 0.9
set cursor-shape bar
set cursor-blink on
set copy-on-select off
set option-key characters
set quick-terminal-position left
set quick-terminal-size 25%
set quick-terminal-autohide off
set relay relay.example.org";
const EACH_OPTION_IN_SCHEME: &str = "(set-options!
 :new-tab-folder \"~/work\"
 :new-tab-command '(\"codex\")
 :new-tab-resume-command '(\"codex\" \"resume\" \"{session}\")
 :start-agents :at-once
 :start-maximised #t
 :notifications #f
 :font-families '(\"Hack\" \"Menlo\")
 :font-size 15
 :window-padding-x 12
 :bright-bold #t
 :opacity 0.9
 :cursor-shape :bar
 :cursor-blink #t
 :copy-on-select #f
 :option-key :characters
 :quick-terminal-position :left
 :quick-terminal-size 25
 :quick-terminal-autohide #f
 :relay \"relay.example.org\")";
const REVIEW: &str = "(define-command 'review (lambda () (log-message \"review\")))";

fn world_with_the_lines(lines: &str) -> World {
    World::of_hanji(&[("hanjirc", lines)])
}

fn applied(lines: &str) -> World {
    let world = world_with_the_lines(lines);
    assert_eq!(world.left_out(), [], "{lines}");
    world
}

fn size_of_the_letters(world: &World) -> Option<f32> {
    world.runtime.layers().options.font_size
}

fn appearances(world: &World) -> Appearances {
    world.runtime.layers().options.description().appearances
}

fn order_with(command: &str, argument: Data) -> Order {
    Order {
        command: command.to_owned(),
        arguments: vec![argument],
    }
}

fn runs(world: &World, written: &str) -> Option<Order> {
    let layers = world.runtime.layers();
    layers
        .order_of(Combination::written(written).unwrap())
        .cloned()
}

fn commands_of_a_new_tab(world: &mut World) -> (Command, Option<Command>) {
    world.forget();
    world.press("cmd+t");
    let requests = world.requests();
    let [TabRequest::Open { start, resume, .. }] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    (start.clone(), resume.clone())
}

fn codex() -> Command {
    Command {
        program: "codex".to_owned(),
        arguments: Vec::new(),
    }
}

fn rgb(number: u32) -> Rgb {
    let [_, red, green, blue] = number.to_be_bytes();
    Rgb::new(red, green, blue)
}

#[derive(Clone, Copy)]
enum PlaceOfAColour {
    Text,
    Bold,
    Background,
    Cursor,
    CursorText,
    Selection,
    SelectionText,
    Named(usize),
}

impl PlaceOfAColour {
    fn holds(self, color: Rgb, colors: &mut Colors) {
        match self {
            Self::Text => colors.text = color,
            Self::Bold => colors.bold = Some(color),
            Self::Background => colors.background = color,
            Self::Cursor => colors.cursor = color,
            Self::CursorText => colors.cursor_text = Some(color),
            Self::Selection => colors.selection = color,
            Self::SelectionText => colors.selection_text = Some(color),
            Self::Named(number) => colors.named[number] = color,
        }
    }
}

#[test]
fn an_option_has_from_a_line_the_value_that_a_scheme_file_gives_it() {
    let by_the_lines = applied(EACH_OPTION);
    let by_a_scheme_file = World::of_hanji(&[("init.scm", EACH_OPTION_IN_SCHEME)]);

    let [by_the_lines, by_a_scheme_file] =
        [by_the_lines, by_a_scheme_file].map(|world| world.runtime.layers().options.clone());
    assert_eq!(by_the_lines, by_a_scheme_file);
}

#[test]
fn an_option_with_two_or_three_values_takes_the_others_too() {
    let world = applied(
        "set start-agents when-shown\nset start-maximised off\nset notifications on\n\
         set bright-bold off\nset cursor-shape underline\nset cursor-blink off\n\
         set copy-on-select on\nset option-key alt",
    );

    let options = &world.runtime.layers().options;
    assert_eq!(options.start_agents, Some(StartAgents::WhenShown));
    assert_eq!(options.start_maximised, Some(false));
    assert_eq!(options.notifications, Some(true));
    assert_eq!(options.bright_bold, Some(false));
    assert_eq!(options.cursor_shape, Some(CursorShape::Underline));
    assert_eq!(options.cursor_blinks, Some(false));
    assert_eq!(options.copies_on_select, Some(true));
    assert_eq!(options.option_key, Some(OptionKey::Alt));
    let world = applied("set cursor-shape block");
    let options = &world.runtime.layers().options;
    assert_eq!(options.cursor_shape, Some(CursorShape::Block));
}

#[test]
fn a_new_tab_has_no_resume_command_when_a_line_takes_it_away_or_only_sets_the_other() {
    for lines in [
        "set new-tab-command codex\nset new-tab-resume-command off",
        "set new-tab-command codex\nset font-families NoSuchFont Menlo",
    ] {
        let mut world = applied(lines);

        assert_eq!(
            commands_of_a_new_tab(&mut world),
            (codex(), None),
            "{lines}"
        );
    }
}

#[test]
fn the_colours_that_no_line_sets_stay_in_each_appearance() {
    let default = appearances(&world_with_the_lines(""));

    let world =
        applied("set terminal-foreground #222222 #dddddd\nset terminal-background #fafafa #101010");

    let wanted = Appearances {
        light: Colors {
            text: rgb(0x22_2222),
            background: rgb(0xfa_fafa),
            ..default.light
        },
        dark: Colors {
            text: rgb(0xdd_dddd),
            background: rgb(0x10_1010),
            ..default.dark
        },
        ..default
    };
    assert_eq!(appearances(&world), wanted);
}

#[test]
fn each_colour_of_the_terminals_reaches_its_place_in_both_appearances() {
    let default = appearances(&world_with_the_lines(""));
    let changed = rgb(0xff_0001);
    let of_their_own = [
        ("foreground", PlaceOfAColour::Text),
        ("bold", PlaceOfAColour::Bold),
        ("background", PlaceOfAColour::Background),
        ("cursor", PlaceOfAColour::Cursor),
        ("cursor-text", PlaceOfAColour::CursorText),
        ("selection", PlaceOfAColour::Selection),
        ("selection-text", PlaceOfAColour::SelectionText),
    ]
    .map(|(name, place)| (name.to_owned(), place));
    let named = (0..16).map(|number| (format!("color-{number}"), PlaceOfAColour::Named(number)));

    for (name, place) in of_their_own.into_iter().chain(named) {
        let mut wanted = default;
        place.holds(changed, &mut wanted.light);
        place.holds(changed, &mut wanted.dark);

        let world = applied(&format!("set terminal-{name} #ff0001"));

        assert_eq!(appearances(&world), wanted, "{name}");
    }
}

#[test]
fn a_colour_that_can_be_off_is_that_of_its_appearance() {
    let default = appearances(&world_with_the_lines(""));

    let world =
        applied("set terminal-bold #aa0000 #ffaa00\nset terminal-selection-text off #fefefe");

    let wanted = Appearances {
        light: Colors {
            bold: Some(rgb(0xaa_0000)),
            ..default.light
        },
        dark: Colors {
            bold: Some(rgb(0xff_aa00)),
            selection_text: Some(rgb(0xfe_fefe)),
            ..default.dark
        },
        ..default
    };
    assert_eq!(appearances(&world), wanted);
}

#[test]
fn off_takes_away_the_colour_that_a_look_sets() {
    let default = appearances(&world_with_the_lines(""));
    let paper = (
        "looks/paper",
        "set terminal-bold #aa0000\nset terminal-cursor-text #101010\n\
         set terminal-selection-text #fefefe",
    );

    let with_the_look = World::of_hanji(&[paper, ("hanjirc", "look paper")]);
    let with_off = World::of_hanji(&[
        paper,
        (
            "hanjirc",
            "look paper\nset terminal-bold off\nset terminal-cursor-text off\n\
             set terminal-selection-text off",
        ),
    ]);

    let of_the_look = appearances(&with_the_look);
    for colors in [of_the_look.light, of_the_look.dark] {
        assert_eq!(
            [colors.bold, colors.cursor_text, colors.selection_text],
            [0xaa_0000, 0x10_1010, 0xfe_fefe].map(|number| Some(rgb(number)))
        );
    }
    assert_eq!(with_off.left_out(), []);
    assert_eq!(appearances(&with_off), default);
}

#[test]
fn a_key_of_a_line_runs_its_command_and_the_default_keys_stay() {
    let default = world_with_the_lines("");

    let mut world = applied("bind cmd+k new-tab");

    assert_eq!(runs(&world, "cmd+k"), Some(order("new-tab")));
    for binding in &default.runtime.layers().default.definitions.bindings {
        let layers = world.runtime.layers();
        assert_eq!(
            layers.order_of(binding.key),
            default.runtime.layers().order_of(binding.key)
        );
    }
    assert!(world.press("cmd+k"));
    assert!(matches!(
        world.requests().as_slice(),
        [TabRequest::Open { .. }]
    ));
}

#[test]
fn a_key_of_a_line_reaches_the_window() {
    let world = applied("bind opt+k new-tab");

    let bound = Combination::written("opt+k").unwrap().for_the_window();
    let keys = world.runtime.layers().keys_for_the_window();
    assert!(keys.contains(&bound.unwrap()));
}

#[test]
fn a_key_of_a_line_gives_the_command_its_argument() {
    let world = applied(
        "bind cmd+opt+3 select-tab-at 3\nbind cmd+opt+w open-tab-in \"~/my work\"\n\
         bind cmd+opt+e open-tab-in ~/work\nset new-tab-folder \"~/my work\"",
    );

    for (key, wanted) in [
        ("cmd+opt+3", order_with("select-tab-at", Data::Integer(3))),
        ("cmd+opt+w", order_with("open-tab-in", text("~/my work"))),
        ("cmd+opt+e", order_with("open-tab-in", text("~/work"))),
    ] {
        assert_eq!(runs(&world, key), Some(wanted));
    }
    let options = &world.runtime.layers().options;
    assert_eq!(options.new_tab_folder.as_deref(), Some("~/my work"));
}

#[test]
fn a_key_of_a_line_runs_a_command_of_a_scheme_file_with_a_number_in_quotes_as_a_text() {
    let init = "(define-value 'seen #f)
                (define-command 'note (lambda (given) (set-value! 'seen given)))";
    let mut world =
        World::of_hanji(&[("init.scm", init), ("hanjirc", "bind cmd+opt+n note \"3\"")]);
    assert_eq!(world.left_out(), []);

    world.press("cmd+opt+n");

    assert_eq!(world.seen(), text("3"));
}

#[test]
fn a_default_key_that_a_line_binds_runs_the_command_of_the_line() {
    let world = applied("bind cmd+t open-folders");

    assert_eq!(runs(&world, "cmd+t"), Some(order("open-folders")));
}

#[test]
fn a_key_of_a_line_is_written_as_a_key_of_the_lisp() {
    for key in ["ctrl+shift+k", "opt+cmd+enter", "cmd+[", "cmd++", "f5"] {
        let world = applied(&format!("bind {key} new-tab"));

        assert_eq!(runs(&world, key), Some(order("new-tab")), "{key}");
    }
}

#[test]
fn a_key_of_a_line_gives_its_arguments_in_their_order() {
    let init = "(define-command 'note (lambda (number words) #t))";
    let lines = "bind cmd+opt+n note -2.5 \"a b\"";
    let world = World::of_hanji(&[("init.scm", init), ("hanjirc", lines)]);
    assert_eq!(world.left_out(), []);

    let wanted = Order {
        command: "note".to_owned(),
        arguments: vec![Data::Decimal(-2.5), text("a b")],
    };
    assert_eq!(runs(&world, "cmd+opt+n"), Some(wanted));
}

#[test]
fn a_line_takes_the_place_of_the_default_key_of_a_command_that_the_person_replaced() {
    let init = "(define-command 'toggle-drawer (lambda (side) #t))";
    let lines = "bind cmd+j toggle-drawer left";
    let world = World::of_hanji(&[("init.scm", init), ("hanjirc", lines)]);
    assert_eq!(world.left_out(), []);

    let wanted = order_with("toggle-drawer", text("left"));
    assert_eq!(runs(&world, "cmd+j"), Some(wanted));
}

#[test]
fn a_default_key_that_a_line_takes_away_runs_nothing_and_the_others_stay() {
    let mut world = applied("unbind cmd+o");

    assert_eq!(runs(&world, "cmd+o"), None);
    assert!(!world.press("cmd+o"));
    assert_eq!(runs(&world, "cmd+t"), Some(order("new-tab")));
}

#[test]
fn a_line_may_set_what_the_default_configuration_sets() {
    let world = World::of_hanji(&[
        ("init.scm", REVIEW),
        (
            "hanjirc",
            "set font-size 15\nbind cmd+t review\nset color-text-primary #000000",
        ),
    ]);

    assert_eq!(world.left_out(), []);
    assert_eq!(runs(&world, "cmd+t"), Some(order("review")));
}

#[test]
fn a_wrong_line_costs_itself_alone() {
    let world = world_with_the_lines(
        "set font-size 15\nset color-background-show #d2e3ff\nset cursor-shape bar",
    );

    assert_eq!(world.left_out(), [at("hanjirc:2:5", Kind::UnknownName)]);
    let options = &world.runtime.layers().options;
    assert_eq!(options.font_size, Some(15.0));
    assert_eq!(options.cursor_shape, Some(CursorShape::Bar));
}

#[test]
fn a_file_of_lines_alone_changes_what_its_lines_set() {
    let default = World::of_hanji(&[]);

    let world = applied("set font-size 15");

    let mut wanted = default.runtime.layers().options.clone();
    wanted.font_size = Some(15.0);
    assert_eq!(world.runtime.layers().options, wanted);
    assert_eq!(world.runtime.trees(), default.runtime.trees());
    assert_eq!(world.notices(), Vec::<String>::new());
    assert_eq!(
        world.log(),
        ["the configuration of the user is in force, read from hanjirc"]
    );
}

#[test]
fn the_file_and_its_look_are_among_the_files_that_came_into_force() {
    let files = [
        ("init.scm", REVIEW),
        ("hanjirc", "look paper"),
        ("looks/paper", "set size-row 54"),
    ];

    let world = World::of_hanji(&files);

    let mut effects = world.effects.iter();
    let held = effects.find_map(|effect| {
        if let Effect::CameIntoForce { files, .. } = effect {
            Some(files.clone())
        } else {
            None
        }
    });
    let wanted = files.map(|(name, text)| (name.to_owned(), text.as_bytes().to_vec()));
    assert_eq!(held, Some(wanted.to_vec()));
}

#[test]
fn a_scheme_file_that_is_saved_leaves_the_lines_in_force() {
    let lines = ("hanjirc", "set font-size 15");
    let mut world = World::of_hanji(&[("init.scm", ""), lines]);

    world.save_the_files(&[("init.scm", "(bind-key \"cmd+k\" 'new-tab)"), lines]);

    assert_eq!(runs(&world, "cmd+k"), Some(order("new-tab")));
    assert_eq!(size_of_the_letters(&world), Some(15.0));
}

#[test]
fn a_line_that_is_taken_out_gives_the_default_value_back() {
    let mut world = applied("set font-size 15\nbind cmd+k new-tab");

    world.save_the_files(&[]);

    assert_eq!(size_of_the_letters(&world), Some(14.0));
    assert_eq!(runs(&world, "cmd+k"), None);
    assert_eq!(world.notices(), Vec::<String>::new());
}

#[test]
fn no_line_comes_into_force_with_scheme_files_that_do_not_work() {
    let mut world = applied("set font-size 15");

    world.save_the_files(&[
        ("init.scm", "(bind-key \"cmd+k\" 'new-tab"),
        ("hanjirc", "set font-size 18"),
    ]);

    assert_eq!(size_of_the_letters(&world), Some(15.0));
    let notices = world.notices();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("init.scm:1:"), "{notices:?}");
}

#[test]
fn no_line_comes_into_force_when_a_part_of_the_person_fails_with_its_value() {
    let part = (
        "init.scm",
        "(define (size-in options)
           (get (car (filter (lambda (option) (eq? (get option :option) :font-size)) options))
                :value))
         (define-part :settings
           (lambda (view options)
             (if (> (size-in options) 20) (car '()) (column))))",
    );
    let mut world = World::of_hanji(&[part, ("hanjirc", "set font-size 15")]);
    assert_eq!(world.notices(), Vec::<String>::new());
    let shape = world.runtime.layers().options.cursor_shape;

    world.save_the_files(&[part, ("hanjirc", "set font-size 24\nset cursor-shape bar")]);

    let options = &world.runtime.layers().options;
    assert_eq!(
        (options.font_size, options.cursor_shape),
        (Some(15.0), shape)
    );
    let notices = world.notices();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].contains("init.scm:6:"), "{notices:?}");
}

#[test]
fn a_configuration_whose_lines_are_all_wrong_comes_into_force_without_them() {
    let init = format!("{REVIEW} (bind-key \"cmd+r\" 'review)");

    let world = World::of_hanji(&[
        ("init.scm", &init),
        ("hanjirc", "set font-sise 15\nbind cmd+k reveiw\nlook Paper"),
    ]);

    assert_eq!(runs(&world, "cmd+r"), Some(order("review")));
    assert_eq!(
        world.left_out(),
        [
            at("hanjirc:1:5", Kind::UnknownName),
            at("hanjirc:2:12", Kind::Value),
            at("hanjirc:3:6", Kind::Value),
        ]
    );
}
