use hanji_lisp::{Group, Offer, Parameter, Shape, Takes};

use crate::offers::{
    MOST_BYTES_OF_DATA, Texts, any_integer, data, needing, number, offer, one_of, text,
};
use crate::view::TerminalOfATab;

const ANSWER: &str = "#t or a refusal";

fn id() -> Parameter {
    Parameter::new("id", any_integer())
}

fn place_from_1() -> Parameter {
    let from_1 = Takes::Integer {
        least: 1,
        most: i64::MAX,
    };
    Parameter::new("place", from_1)
}

fn terminal() -> Parameter {
    Parameter::new("terminal", one_of(&TerminalOfATab::WORDS))
}

fn on_values() -> Vec<Offer> {
    vec![
        offer(
            ("view", Group::Running),
            Shape::default(),
            &Texts {
                gives: "the table that a part gets as its argument",
                sentence: "Gives the tabs and the state of the window as they are now.",
                example: "(get (view) :selected)",
            },
        ),
        offer(
            ("set-value!", Group::Running),
            needing(vec![
                Parameter::new("name", Takes::Symbol),
                Parameter::new("new", data()),
            ]),
            &Texts {
                gives: "#t",
                sentence: "Changes a value that `define-value` declared.",
                example: "(set-value! 'list-shown #f)",
            },
        ),
    ]
}

fn on_tabs() -> Vec<Offer> {
    vec![
        offer(
            ("open-tab", Group::Running),
            Shape {
                properties: vec![
                    Parameter::new(":folder", text(MOST_BYTES_OF_DATA)),
                    Parameter::new(":command", Takes::Anything),
                    Parameter::new(":resume-command", Takes::Anything),
                ],
                ..Shape::default()
            },
            &Texts {
                gives: "the `:id` of the tab or a refusal",
                sentence: "Opens a tab and shows it. What is left out comes from the options.",
                example: "(open-tab :folder \"~/work\" :command '(\"codex\"))",
            },
        ),
        offer(
            ("close-tab", Group::Running),
            needing(vec![id()]),
            &Texts {
                gives: ANSWER,
                sentence: "Closes a tab. The app asks the user when something in it still works.",
                example: "(close-tab 1)",
            },
        ),
        offer(
            ("move-tab", Group::Running),
            needing(vec![id(), place_from_1()]),
            &Texts {
                gives: ANSWER,
                sentence: "Moves a tab to a place in the order, counted from 1.",
                example: "(move-tab 1 1)",
            },
        ),
        offer(
            ("name-tab", Group::Running),
            needing(vec![
                id(),
                Parameter::new("name", text(MOST_BYTES_OF_DATA)).or_false(),
            ]),
            &Texts {
                gives: ANSWER,
                sentence: "Gives a tab a name, or none with `#f`.",
                example: "(name-tab 1 \"review\")",
            },
        ),
        offer(
            ("open-drawer", Group::Running),
            needing(vec![id()]),
            &Texts {
                gives: ANSWER,
                sentence: "Opens the drawer of a tab, which then has the keys.",
                example: "(open-drawer 1)",
            },
        ),
        offer(
            ("close-drawer", Group::Running),
            needing(vec![id()]),
            &Texts {
                gives: ANSWER,
                sentence: "Closes the drawer of a tab.",
                example: "(close-drawer 1)",
            },
        ),
        offer(
            ("send-text", Group::Running),
            needing(vec![
                id(),
                terminal(),
                Parameter::new("text", text(MOST_BYTES_OF_DATA)),
            ]),
            &Texts {
                gives: ANSWER,
                sentence: "Types text into a terminal of a tab. A line end is the key Enter. A \
                           function of add-hook types into the drawer alone.",
                example: "(send-text 1 :agent \"ls\\n\")",
            },
        ),
    ]
}

fn on_the_terminals() -> Vec<Offer> {
    vec![
        offer(
            ("select-tab", Group::Running),
            needing(vec![id()]),
            &Texts {
                gives: ANSWER,
                sentence: "Shows a tab in this window.",
                example: "(select-tab 1)",
            },
        ),
        offer(
            ("focus", Group::Running),
            needing(vec![terminal()]),
            &Texts {
                gives: ANSWER,
                sentence: "Gives the keys to the agent terminal or to the open drawer.",
                example: "(focus :agent)",
            },
        ),
        offer(
            ("copy", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Copies the selection of the terminal with the focus.",
                example: "(copy)",
            },
        ),
        offer(
            ("paste", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Pastes the clipboard into the terminal with the focus.",
                example: "(paste)",
            },
        ),
        offer(
            ("scroll-by", Group::Running),
            needing(vec![Parameter::new("rows", any_integer())]),
            &Texts {
                gives: ANSWER,
                sentence: "Moves the shown rows of the terminal with the focus by a count. A \
                           negative one moves towards the start.",
                example: "(scroll-by -5)",
            },
        ),
        offer(
            ("scroll-to", Group::Running),
            needing(vec![Parameter::new("place", one_of(&[":start", ":end"]))]),
            &Texts {
                gives: ANSWER,
                sentence: "Moves the shown rows of the terminal with the focus to an end.",
                example: "(scroll-to :end)",
            },
        ),
    ]
}

fn on_the_window() -> Vec<Offer> {
    vec![
        offer(
            ("set-font-size!", Group::Running),
            needing(vec![Parameter::new("size", number(6.0, 72.0))]),
            &Texts {
                gives: ANSWER,
                sentence: "Sets the size of the terminal font until the app ends or the option \
                           changes.",
                example: "(set-font-size! 16)",
            },
        ),
        offer(
            ("edit-name", Group::Running),
            needing(vec![id()]),
            &Texts {
                gives: ANSWER,
                sentence: "Makes the name of a tab editable in the text with its `:name-of`.",
                example: "(edit-name 1)",
            },
        ),
        offer(
            ("open-find", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Opens the find bar over the terminal with the focus.",
                example: "(open-find)",
            },
        ),
        offer(
            ("open-command-palette", Group::Running),
            Shape::default(),
            &Texts {
                gives: "#t, #f while something else waits for the person, or a refusal",
                sentence: "Opens the command palette over the window, or closes it when it is \
                           open.",
                example: "(open-command-palette)",
            },
        ),
        offer(
            ("open-settings", Group::Running),
            Shape::default(),
            &Texts {
                gives: "#t",
                sentence: "Opens the settings in the place of the terminals, or closes them when \
                           they are open.",
                example: "(open-settings)",
            },
        ),
        offer(
            ("close-settings", Group::Running),
            Shape::default(),
            &Texts {
                gives: "#t",
                sentence: "Closes the settings.",
                example: "(close-settings)",
            },
        ),
        offer(
            ("close-window", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Closes the window. The agents work on.",
                example: "(close-window)",
            },
        ),
        offer(
            ("toggle-quick-terminal", Group::Running),
            Shape::default(),
            &Texts {
                gives: "#t",
                sentence: "Shows the quick terminal, or hides it when it is shown.",
                example: "(toggle-quick-terminal)",
            },
        ),
        offer(
            ("reload-configuration", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Reads the configuration again after the command has ended.",
                example: "(reload-configuration)",
            },
        ),
    ]
}

fn in_menus_and_panels() -> Vec<Offer> {
    vec![
        offer(
            ("show-menu", Group::Running),
            needing(vec![Parameter::new("entries", Takes::Anything)]),
            &Texts {
                gives: "#t",
                sentence: "Opens a menu of the system, whose items run commands. An entry is \
                           `:line` or a list of a text, the name of a command and its arguments.",
                example: "(show-menu (list (list \"창 닫기\" 'close-window)))",
            },
        ),
        offer(
            ("used-folders", Group::Running),
            Shape::default(),
            &Texts {
                gives: "a list of strings or a refusal",
                sentence: "Gives the folders in which this app opened a tab, the last one first.",
                example: "(used-folders)",
            },
        ),
        offer(
            ("choose-folder", Group::Running),
            Shape {
                rest: Some(Parameter::new("argument", data())),
                ..needing(vec![
                    Parameter::new("text", text(MOST_BYTES_OF_DATA)),
                    Parameter::new("command", Takes::Symbol),
                ])
            },
            &Texts {
                gives: ANSWER,
                sentence: "Lets the user choose a folder, and runs a command with the arguments \
                           and the folder.",
                example: "(choose-folder \"폴더를 골라 주세요\" 'open-tab-in)",
            },
        ),
        offer(
            ("choose-font", Group::Running),
            Shape {
                rest: Some(Parameter::new("argument", data())),
                ..needing(vec![Parameter::new("command", Takes::Symbol)])
            },
            &Texts {
                gives: ANSWER,
                sentence: "Opens a menu of the installed fonts whose letters have one width, and \
                           runs a command with the arguments and the name of the chosen one.",
                example: "(choose-font 'use-font-family)",
            },
        ),
    ]
}

fn on_the_files_of_the_user() -> Vec<Offer> {
    vec![
        offer(
            ("save-option", Group::Running),
            needing(vec![
                Parameter::new("name", Takes::Symbol),
                Parameter::new("value", data()),
            ]),
            &Texts {
                gives: ANSWER,
                sentence: "Writes the value of an option of `set-options!` into `settings.scm`. A \
                           refusal names the file that sets the option already.",
                example: "(save-option :copy-on-select #f)",
            },
        ),
        offer(
            ("start-in", Group::Running),
            needing(vec![Parameter::new("folder", data())]),
            &Texts {
                gives: ANSWER,
                sentence: "Keeps the folder of `:new-tab-folder` as `save-option` does, and ends the \
                           first start. The first tab opens in the folder, also when it was not \
                           kept.",
                example: "(start-in \"~/work\")",
            },
        ),
        offer(
            ("edit-configuration", Group::Running),
            Shape::default(),
            &Texts {
                gives: ANSWER,
                sentence: "Opens `init.scm` in the app that the system opens plain text with, and \
                           makes the file first when it is missing.",
                example: "(edit-configuration)",
            },
        ),
        offer(
            ("open-tab-in-configuration", Group::Running),
            Shape::default(),
            &Texts {
                gives: "the `:id` of the tab or a refusal",
                sentence: "Opens a tab in the folder of the configuration on this computer, with \
                           the commands of the options.",
                example: "(open-tab-in-configuration)",
            },
        ),
    ]
}

pub fn offers() -> Vec<Offer> {
    [
        on_values(),
        on_tabs(),
        on_the_terminals(),
        on_the_window(),
        in_menus_and_panels(),
        on_the_files_of_the_user(),
    ]
    .concat()
}
