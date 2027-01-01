#![cfg(test)]

use hanji_configuration::command_palette::{CommandPalette, ListedCommand, PaletteOfTheWindow};
use hanji_configuration::names::PartName;
use hanji_configuration::request::Act;
use hanji_lisp::{Data, Kind};

use crate::tools::{checked, conditions_of_the_other_views};
use crate::world::{World, command_with, failure_of, is_true, part_with, tab, view_of, works};

const FIELD: &str = "(text :find-field #t \"명령 이름이나 (식)\")";
const OPENS: &str = "(set-value! 'seen (open-command-palette))";
const FIRST_COMMAND: &str = "(get (car (get palette :commands)) ";

fn palette_with(node: &str) -> String {
    format!("(define-part :command-palette (lambda (view palette) {node}))")
}

fn palette_that_fails_when(condition: &str) -> String {
    palette_with(&format!("(if {condition} (car '()) (column {FIELD}))"))
}

fn with_an_answer(condition: &str) -> String {
    format!(
        "(let ((answer (get palette :answer)))
           (and answer (let ((count (length (get answer :lines)))) {condition})))"
    )
}

fn titled(title: &str) -> String {
    format!("(define-command 'review :title {title} (lambda () (log-message \"it ran\")))")
}

fn show_the_palette(world: &mut World, palette: PaletteOfTheWindow) {
    world.runtime.set_the_command_palette(palette);
    world.settle();
}

fn titles_in_force(world: &World) -> Vec<String> {
    let commands = world.runtime.layers().commands_to_find().into_iter();
    commands.map(|command| command.title).collect()
}

#[test]
fn the_shortest_and_the_longest_title_are_titles_of_a_command_that_a_key_runs() {
    for title in ["a".to_owned(), "가".repeat(80)] {
        let mut world = World::with(&titled(&format!("\"{title}\"")));

        world.run("review");

        assert_eq!(titles_in_force(&world), [title]);
        assert_eq!(world.count_in_the_log("it ran"), 1);
    }
}

#[test]
fn a_title_that_is_none_fails_at_the_title() {
    let too_long = format!("\"{}\"", "a".repeat(81));
    for (title, kind) in [
        ("\"\"", Kind::Value),
        ("\"  \"", Kind::Value),
        (&too_long, Kind::Value),
        ("\"one\\ntwo\"", Kind::Value),
        ("'review", Kind::Type),
    ] {
        let failure = failure_of(&titled(title));

        assert_eq!(failure.kind, kind, "{title}");
        assert!(
            failure.to_string().starts_with("init.scm:1:32: "),
            "{failure}"
        );
    }
}

#[test]
fn a_command_without_a_function_and_one_with_another_property_fail() {
    for (form, told) in [
        ("(define-command 'review :title \"리뷰\")", "no function"),
        (
            "(define-command 'review :name \"리뷰\" (lambda () #t))",
            ":name",
        ),
        (
            "(define-command 'review :title \"a\" :title \"b\" (lambda () #t))",
            ":title",
        ),
    ] {
        let failure = failure_of(form).to_string();

        assert!(failure.starts_with("init.scm:1:"), "{failure}");
        assert!(failure.contains(told), "{form}: {failure}");
    }
}

#[test]
fn the_function_gets_the_view_and_a_table_of_the_commands() {
    let words = "(map (lambda (command)
         (text (string-append (symbol->string (get command :name)) \"/\" (get command :title)
           (if (get command :chosen) \"/chosen\" \"\"))))
       (get palette :commands))";
    let node = format!(
        "(column {FIELD} (text (get (car (get view :tabs)) :name)) (text (get palette :text)) {words})"
    );
    let mut world = World::seeing(&palette_with(&node), view_of(vec![tab(1, "결제")]));
    let command = |(name, title): (&str, &str)| ListedCommand {
        name: name.to_owned(),
        title: title.to_owned(),
    };
    let sizes = [
        ("make-font-smaller", "글자 작게"),
        ("make-font-larger", "글자 크게"),
    ];
    for (text, commands, shown) in [
        (
            "글자",
            sizes.map(command).to_vec(),
            &[
                "make-font-smaller/글자 작게",
                "make-font-larger/글자 크게/chosen",
            ][..],
        ),
        ("zzz", Vec::new(), &[]),
    ] {
        let palette = CommandPalette {
            text: text.to_owned(),
            commands,
            chosen: 1,
            answer: None,
        };

        show_the_palette(&mut world, PaletteOfTheWindow::Open(palette));

        let texts = world.texts(PartName::CommandPalette);
        assert_eq!(texts[1..3], ["결제", text]);
        assert_eq!(texts[3..], *shown);
    }
}

#[test]
fn the_part_is_built_only_while_the_palette_is_open() {
    let built = palette_with(&format!("(begin (log-message \"built\") (column {FIELD}))"));
    let mut world = World::with(&built);
    for (palette, wanted) in [
        (PaletteOfTheWindow::Closed, 0),
        (PaletteOfTheWindow::Open(CommandPalette::default()), 1),
        (PaletteOfTheWindow::CannotOpen, 0),
    ] {
        show_the_palette(&mut world, palette);
        world.forget();

        world.change_the_view(|view| view.tabs[0].tab.name.push('!'));

        assert_eq!(world.count_in_the_log("built"), wanted);
        let is_shown = world.runtime.trees().of(PartName::CommandPalette).is_some();
        assert_eq!(is_shown, wanted == 1);
    }
}

#[test]
fn a_palette_with_another_count_of_fields_than_one_fails() {
    for node in [
        "(column)".to_owned(),
        "(column (text :find-field #f \"\"))".to_owned(),
        format!("(column {FIELD} {FIELD})"),
    ] {
        let failure = failure_of(&palette_with(&node));

        assert_eq!(failure.kind, Kind::Value, "{node}");
        assert!(failure.message.contains(":find-field"), "{failure}");
    }
}

#[test]
fn a_palette_that_fails_as_it_opens_keeps_the_configuration_out() {
    let has_the_title = "(member \"리뷰 탭 열기\" (map (lambda (command) (get command :title))
        (get palette :commands)))";
    for condition in ["#t", "(string=? (get palette :text) \"\")", has_the_title] {
        let mut world = World::with(&part_with("(text \"mine\")"));

        world.save(&format!(
            "{} {}",
            titled("\"리뷰 탭 열기\""),
            palette_that_fails_when(condition)
        ));

        assert_eq!(world.list(), ["mine"], "{condition}");
        let notices = world.notices();
        assert!(notices[0].contains("init.scm:"), "{notices:?}");
    }
}

#[test]
fn a_palette_that_fails_with_an_empty_list_alone_comes_into_force() {
    let fails = palette_that_fails_when("(null? (get palette :commands))");

    works(&format!("{} {fails}", titled("\"리뷰\"")));
}

#[test]
fn a_palette_that_fails_with_one_list_alone_is_found_with_it() {
    let count = "(length (get palette :commands))";
    for (number, (condition, told)) in [
        (
            "(and (string=? (get palette :text) \"\") (> (length (get palette :commands)) 1)
              (< (length (get palette :commands)) 64))"
                .to_owned(),
            "the empty field",
        ),
        (
            "(string=? (get palette :text) \"zzz\")".to_owned(),
            "the text `zzz` and no command",
        ),
        (
            format!("(and (= {count} 1) {FIRST_COMMAND}:chosen))"),
            "one command, which is chosen",
        ),
        (
            format!("(and (= {count} 64) (not {FIRST_COMMAND}:chosen)))"),
            "64 commands with titles of 80 characters, of which the last is chosen",
        ),
        (
            "(and (get palette :expression) (not (get palette :answer)))".to_owned(),
            "an expression without an answer",
        ),
        (
            with_an_answer("(and (not (get answer :sentence)) (= count 1))"),
            "an expression and a value of one line",
        ),
        (
            with_an_answer("(= count 130)"),
            "an expression and a value of 130 lines",
        ),
        (
            with_an_answer("(and (get answer :sentence) (= count 3))"),
            "an expression and an error with three lines",
        ),
        (
            with_an_answer("(and (get answer :sentence) (= count 0))"),
            "an expression and a refusal",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let fails = palette_that_fails_when(&condition);
        let other = "(define-command 'tidy (lambda () #t))";
        let init = format!("{} {other} {fails}", titled("\"리뷰\""));

        let (output, text) = checked(&format!("command-palette-list-{number}"), &init);

        assert!(text.contains(told), "{condition}: {text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_palette_that_fails_with_one_view_alone_is_found_with_it() {
    let without_a_tab = ("(null? (get view :tabs))".to_owned(), "that has no tab");
    let conditions = conditions_of_the_other_views()
        .into_iter()
        .chain([without_a_tab]);
    for (number, (condition, view)) in conditions.enumerate() {
        let fails = palette_that_fails_when(&condition);

        let (output, text) = checked(&format!("command-palette-view-{number}"), &fails);

        assert!(text.contains(view), "{condition}: {text}");
        assert!(text.contains("and the empty field"), "{text}");
        assert_eq!(output.status, 1);
    }
}

#[test]
fn a_command_opens_the_palette_and_one_whose_key_closed_it_leaves_it_closed() {
    let open = PaletteOfTheWindow::Open(CommandPalette::default());
    for (palette, acts) in [
        (
            PaletteOfTheWindow::Closed,
            &[Act::OpenOrCloseTheCommandPalette][..],
        ),
        (open, &[]),
    ] {
        let mut world = World::with(&command_with(OPENS));
        show_the_palette(&mut world, palette);

        world.run("go");

        assert!(is_true(&world.seen()));
        assert_eq!(world.acts(), acts);
    }
}

#[test]
fn a_command_that_cannot_open_the_palette_gets_false_and_no_notice() {
    let mut waits = World::with(&command_with(OPENS));
    show_the_palette(&mut waits, PaletteOfTheWindow::CannotOpen);
    let menu = "(show-menu (list (list \"새 탭\" 'new-tab)))";
    let right_after_a_menu = World::with(&command_with(&format!("(begin {menu} {OPENS})")));
    for mut world in [waits, right_after_a_menu] {
        world.run("go");

        assert_eq!(world.seen(), Data::Boolean(false));
        assert!(!world.acts().contains(&Act::OpenOrCloseTheCommandPalette));
        assert_eq!(world.notices(), [""; 0]);
    }
}
