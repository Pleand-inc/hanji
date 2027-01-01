use hanji_lisp::{FaultsStand, Group, Offer, Parameter, Shape, Takes};

use crate::moments::Moment;
use crate::names::PartName;
use crate::offers::{
    KIBIBYTE, MOST_BYTES_OF_DATA, Texts, data, needing, number, offer, one_of, text,
};
use crate::quick_terminal::Edge;

fn at_the_argument(needed: Vec<Parameter>) -> Shape {
    Shape {
        needed,
        faults_stand: FaultsStand::AtTheArgument,
        ..Shape::default()
    }
}

fn key() -> Parameter {
    Parameter::new("key", text(KIBIBYTE))
}

fn definitions() -> Vec<Offer> {
    let name = || Parameter::new("name", Takes::Symbol);
    let function = || Parameter::new("function", Takes::Function);
    vec![
        offer(
            ("define-command", Group::Loading),
            Shape {
                rest: Some(Parameter::new(":title title function", Takes::Anything)),
                ..at_the_argument(vec![name()])
            },
            &Texts {
                gives: "#t",
                sentence: "Makes a command that a key or a click runs by its name. The command \
                           palette shows its title, which can be left out.",
                example: "(define-command 'review :title \"리뷰 탭 열기\" \
                          (lambda () (open-tab :folder \"~/review\")))",
            },
        ),
        offer(
            ("define-part", Group::Loading),
            at_the_argument(vec![
                Parameter::new("name", one_of(&PartName::ALL.map(PartName::word))),
                function(),
            ]),
            &Texts {
                gives: "#t",
                sentence: "Sets the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, \
                           `:settings`, `:first-start` or `:command-palette` to a function that \
                           returns one node. It takes the view, that of `:find-bar` the view and \
                           the table of the search, that of `:settings` the view and a list with a \
                           table for each option, that of `:first-start` the view and a list of the \
                           folders that it offers, and that of `:command-palette` the view and the \
                           table of the commands.",
                example: "(define-part :tab-bar (lambda (view) (text (get view :device))))",
            },
        ),
        offer(
            ("define-value", Group::Loading),
            at_the_argument(vec![name(), Parameter::new("first", data())]),
            &Texts {
                gives: "#t",
                sentence: "Declares a value that lasts until the app ends, with its first value.",
                example: "(define-value 'list-shown #t)",
            },
        ),
    ]
}

fn examples() -> Vec<Offer> {
    let name = || Parameter::new("name", Takes::Anything);
    vec![
        offer(
            ("define-example", Group::Loading),
            Shape {
                rest: Some(Parameter::new(
                    ":width points :height points function",
                    Takes::Anything,
                )),
                ..at_the_argument(vec![name()])
            },
            &Texts {
                gives: "#t",
                sentence: "Declares an example, which no window shows: the node that a function \
                           returns for `:light` or `:dark`.",
                example: "(define-example \"줄\" :width 240 :height 30 \
                          (lambda (appearance) (row (text \"결제\"))))",
            },
        ),
        offer(
            ("define-window-example", Group::Loading),
            at_the_argument(vec![name(), Parameter::new("view", Takes::Table)]),
            &Texts {
                gives: "#t",
                sentence: "Declares an example that is the part `:window` with a written view, in \
                           which each name may be left out.",
                example: "(define-window-example \"창\" \
                          (table :tabs (list (table :name \"로그인\"))))",
            },
        ),
    ]
}

fn keys() -> Vec<Offer> {
    vec![
        offer(
            ("bind-key", Group::Loading),
            Shape {
                rest: Some(Parameter::new("argument", data())),
                ..at_the_argument(vec![key(), Parameter::new("command", Takes::Symbol)])
            },
            &Texts {
                gives: "#t",
                sentence: "Makes a key run a command with the arguments that follow its name. With \
                           `global:` before it, the key runs `toggle-quick-terminal` alone, in \
                           every app.",
                example: "(bind-key \"cmd+opt+n\" 'close-window)",
            },
        ),
        offer(
            ("unbind-key", Group::Loading),
            at_the_argument(vec![key()]),
            &Texts {
                gives: "#t",
                sentence: "Takes a key of the default configuration away.",
                example: "(unbind-key \"cmd+t\")",
            },
        ),
    ]
}

fn moments() -> Offer {
    offer(
        ("add-hook", Group::Loading),
        at_the_argument(vec![
            Parameter::new("moment", one_of(&Moment::ALL.map(Moment::word))),
            Parameter::new("function", Takes::Function),
        ]),
        &Texts {
            gives: "#t",
            sentence: "Adds a function that runs with the number of a tab when its agent begins to \
                       wait for the person, which is :tab-blocked, is done, which is :tab-done, or \
                       reports an error, which is :tab-error. It waits while the person types. It \
                       calls what a command calls, but gives an agent no text and opens nothing \
                       in which a person types or chooses.",
            example: "(add-hook :tab-done (lambda (id) (open-drawer id)))",
        },
    )
}

pub(super) fn properties_of_the_options() -> [(&'static str, Takes); 21] {
    [
        (":new-tab-folder", Takes::Anything),
        (":new-tab-command", Takes::Anything),
        (":new-tab-resume-command", Takes::Anything),
        (":start-agents", one_of(&[":when-shown", ":at-once"])),
        (":start-maximised", Takes::Boolean),
        (":notifications", Takes::Boolean),
        (":font-families", Takes::Texts),
        (":font-size", number(6.0, 72.0)),
        (":window-padding-x", number(0.0, 100.0)),
        (":bright-bold", Takes::Boolean),
        (":light-colors", Takes::Anything),
        (":dark-colors", Takes::Anything),
        (":opacity", number(0.2, 1.0)),
        (":cursor-shape", one_of(&[":block", ":bar", ":underline"])),
        (":cursor-blink", Takes::Boolean),
        (":copy-on-select", Takes::Boolean),
        (":option-key", one_of(&[":alt", ":characters"])),
        (
            ":quick-terminal-position",
            one_of(&Edge::ALL.map(Edge::word)),
        ),
        (":quick-terminal-size", number(10.0, 100.0)),
        (":quick-terminal-autohide", Takes::Boolean),
        (":relay", Takes::Anything),
    ]
}

fn options() -> Offer {
    offer(
        ("set-options!", Group::Loading),
        Shape {
            properties: properties_of_the_options()
                .into_iter()
                .map(|(name, takes)| Parameter::new(name, takes))
                .collect(),
            ..at_the_argument(Vec::new())
        },
        &Texts {
            gives: "#t",
            sentence: "Sets what no part draws: the new tab, the window at the start, the \
                       notifications, the fonts, the colours, the cursor, the Option key, the \
                       quick terminal and the relay.",
            example: "(set-options! :new-tab-folder \"~/work\" :font-size 13)",
        },
    )
}

pub fn offers() -> Vec<Offer> {
    let mut offers = definitions();
    offers.extend(examples());
    offers.extend(keys());
    offers.push(moments());
    offers.push(options());
    offers.extend([
        offer(
            ("claude-command", Group::LoadingAndRunning),
            Shape::default(),
            &Texts {
                gives: "a list of strings",
                sentence: "Gives the start command that hanji ships for Claude Code.",
                example: "(claude-command)",
            },
        ),
        offer(
            ("claude-resume-command", Group::LoadingAndRunning),
            Shape::default(),
            &Texts {
                gives: "a list of strings",
                sentence: "Gives the resume command that hanji ships for Claude Code.",
                example: "(claude-resume-command)",
            },
        ),
        offer(
            ("log-message", Group::Everywhere),
            needing(vec![Parameter::new("text", text(MOST_BYTES_OF_DATA))]),
            &Texts {
                gives: "#t",
                sentence: "Writes a line to the log of the configuration.",
                example: "(log-message \"ready\")",
            },
        ),
    ]);
    offers
}
