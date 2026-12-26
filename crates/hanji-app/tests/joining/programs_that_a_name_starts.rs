#![cfg(test)]

use std::fs;

use hanji_configuration::offers;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::told::Clipboard;
use hanji_lisp::{Group, Offer};
use hanji_protocol::tabs::TabChange;
use hanji_protocol::terminal::State;
use hanji_protocol::viewer::FromViewer;

use crate::holder_of_a_test::HolderOfATest;
use crate::pressed_keys::command;
use crate::world::{World, tab, tabs};

const SHOW_ANOTHER_TAB: [&str; 2] = ["select-tab", "close-tab"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Program {
    AgentOf(u64),
    OfANewTab,
    OfADrawer,
}

fn program_of(change: &TabChange) -> Option<Program> {
    match change {
        TabChange::Open(_) => Some(Program::OfANewTab),
        TabChange::OpenDrawer { .. } => Some(Program::OfADrawer),
        TabChange::Close { .. }
        | TabChange::Move { .. }
        | TabChange::Name { .. }
        | TabChange::CloseDrawer { .. } => None,
    }
}

fn programs_asked_for(world: &World) -> Vec<Program> {
    let heard = world.holder.heard.iter();
    heard
        .filter_map(|message| {
            if let FromViewer::Start(start) = message {
                Some(Program::AgentOf(start.terminal.0 / 10))
            } else if let FromViewer::ChangeTabs(asked) = message {
                program_of(&asked.change)
            } else {
                None
            }
        })
        .collect()
}

fn with_the_command(holder: HolderOfATest, body: &str) -> World {
    let commands = format!(
        "(define-value 'list-shown #t)
         (define-command 'close-window (lambda () (close-window)))
         (define-command 'open-tab-in (lambda (folder) (open-tab :folder folder)))
         (define-command 'use-font-family (lambda (family) family))
         (define-command 'called (lambda () {body}))
         (bind-key \"cmd+g\" 'called)"
    );
    let mut world = World::with(holder, &commands);
    world.forget();
    world
}

fn with_the_last_two_of_four_agents_off(body: &str) -> World {
    let mut holder = HolderOfATest::with(tabs(4));
    for agent in [30, 40] {
        holder.set_the_state_of(agent, State::NotStarted);
    }
    with_the_command(holder, body)
}

#[test]
fn a_tab_that_is_off_starts_after_it_was_selected_and_after_its_neighbour_closed() {
    let mut selecting = with_the_last_two_of_four_agents_off("(select-tab 3)");
    selecting.press_and_let_go(command("g"));
    assert_eq!(programs_asked_for(&selecting), [Program::AgentOf(3)]);

    let mut closing = with_the_last_two_of_four_agents_off("(close-tab 3)");
    closing.press_and_let_go(command("3"));
    closing.holder.set_the_state_of(30, State::Running);
    closing.settle();
    closing.forget();
    closing.press_and_let_go(command("g"));
    closing.tell_the_tabs(vec![tab(1), tab(2), tab(4)]);
    closing.holder.accept_the_last();
    closing.settle();
    assert_eq!(closing.shown_tab(), Some(4));
    assert_eq!(programs_asked_for(&closing), [Program::AgentOf(4)]);
}

fn is_allowed_in_a_command(offer: &Offer) -> bool {
    match offer.allowed {
        Group::Everywhere
        | Group::Running
        | Group::LoadingAndRunning
        | Group::BuildingAndRunning => true,
        Group::Loading | Group::Building => false,
    }
}

fn answer_what_was_asked(world: &mut World) {
    let asks_for_the_clipboard = |order: &Order| matches!(order, Order::ReadTheClipboard { .. });
    if world.orders.iter().any(asks_for_the_clipboard) {
        world.give_the_clipboard(Clipboard::Text("pasted".to_owned()));
    }
    let changes_the_tabs = |message: &FromViewer| matches!(message, FromViewer::ChangeTabs(_));
    if programs_asked_for(world).contains(&Program::OfANewTab) {
        world.tell_the_tabs(tabs(2));
        world.holder.accept_the_last_with(2);
    } else if world.holder.heard.iter().any(changes_the_tabs) {
        world.holder.accept_the_last();
    }
    world.settle();
}

#[test]
fn each_other_name_of_the_app_starts_no_program_but_a_new_tab_and_a_drawer() {
    let others = offers::all().into_iter().filter(|offer| {
        is_allowed_in_a_command(offer) && !SHOW_ANOTHER_TAB.contains(&offer.name.as_str())
    });
    for Offer { name, example, .. } in others {
        let body = format!("(begin {example} (log-message \"after the call\"))");
        let mut world = with_the_command(HolderOfATest::with(tabs(1)), &body);

        world.press_and_let_go(command("g"));
        answer_what_was_asked(&mut world);

        let log = world.folder.join("Library/Logs/hanji/configuration.log");
        let log = fs::read_to_string(log).unwrap();
        assert!(log.contains("after the call"), "{name}: {log}");
        let wanted = match name.as_str() {
            "open-tab" | "open-tab-in-configuration" => vec![Program::OfANewTab],
            "open-drawer" => vec![Program::OfADrawer],
            _ => Vec::new(),
        };
        assert_eq!(programs_asked_for(&world), wanted, "{name}");
    }
}
