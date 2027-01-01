#![cfg(test)]

use std::time::Instant;

use hanji_configuration::definitions::Order;
use hanji_configuration::keys::Combination;
use hanji_configuration::loading::ReadFiles;
use hanji_configuration::menu::MenuEntry;
use hanji_configuration::names::PartName;
use hanji_configuration::offers;
use hanji_configuration::request::{
    Act, CameFrom, Effect, FolderRequest, FolderSource, Notice, TabRequest,
};
use hanji_configuration::runtime::{Runtime, Start};
use hanji_configuration::shipped::{ClaudeCommands, Shipped};
use hanji_configuration::view::{
    Condition, Connection, StatusOfATab, TerminalOfATab, View, ViewedTab,
};
use hanji_lisp::{Content, Data};
use hanji_protocol::answer::{Outcome, Refusal};
use hanji_protocol::numbers::{TabNumber, TerminalNumber};
use hanji_protocol::tabs::{Command, Tab};
use hanji_protocol::terminal::Status;

const MOST_SLICES: usize = 100_000;
const NUMBER_BEFORE_THE_FIRST: u64 = 10;
const NEW_TAB: TabNumber = TabNumber(100);
const KEYS_THAT_ACT_ON_THE_SHOWN_TAB: [&str; 9] = [
    "cmd+1",
    "cmd+shift+[",
    "cmd+shift+]",
    "cmd+shift+u",
    "cmd+shift+up",
    "cmd+shift+down",
    "cmd+shift+r",
    "cmd+j",
    "cmd+shift+j",
];
const KEY_OF_THE_COMMAND_PALETTE: &str = if cfg!(windows) {
    "cmd+p"
} else {
    "cmd+shift+p"
};

fn at_place(place: u64) -> TabNumber {
    TabNumber(NUMBER_BEFORE_THE_FIRST + place)
}

fn tab(number: TabNumber) -> ViewedTab {
    ViewedTab {
        tab: Tab {
            number,
            name: format!("탭 {}", number.0),
            place: String::new(),
            folder: "~/work".to_owned(),
            agent: TerminalNumber(number.0 * 10),
            drawer: None,
            drawer_is_open: false,
            last_report_was_seen: false,
        },
        condition: Condition::Running,
        status: None,
        is_the_shell_running: false,
    }
}

fn view_of((count, shown): (u64, u64)) -> View {
    View {
        tabs: (1..=count).map(|place| tab(at_place(place))).collect(),
        selected: Some(at_place(shown)),
        ..view_without_a_tab()
    }
}

fn view_without_a_tab() -> View {
    View {
        connection: Connection::Attached,
        ..View::default()
    }
}

fn view_with_an_open_drawer(focus: TerminalOfATab) -> View {
    let mut view = view_of((3, 2));
    for held in &mut view.tabs {
        held.tab.drawer_is_open = held.tab.number == at_place(2);
    }
    View { focus, ..view }
}

fn claude() -> ClaudeCommands {
    ClaudeCommands::reporting_through("/hanji-holder report")
}

fn command_of(words: &[String]) -> Command {
    let (program, arguments) = words.split_first().unwrap();
    Command {
        program: program.clone(),
        arguments: arguments.to_vec(),
    }
}

struct World {
    runtime: Runtime,
    refusal: Option<Refusal>,
    effects: Vec<Effect>,
    now: Instant,
}

impl World {
    fn seeing(view: View) -> Self {
        Self::started(view, Start::WithTheDefault)
    }

    fn started(view: View, start: Start) -> Self {
        let language = offers::language().unwrap();
        let shipped = Shipped::with_the_default(claude());
        let mut world = Self {
            runtime: Runtime::of((language, shipped), view, start),
            refusal: None,
            effects: Vec::new(),
            now: Instant::now(),
        };
        world.settle();
        world.effects.clear();
        world
    }

    fn whose_holder_refuses(view: View, refusal: Refusal) -> Self {
        Self {
            refusal: Some(refusal),
            ..Self::seeing(view)
        }
    }

    fn settle(&mut self) {
        for _ in 0..MOST_SLICES {
            if !self.runtime.has_work() && !self.runtime.wants_a_frame() {
                return;
            }
            self.runtime.a_frame_is_due();
            self.runtime.advance(self.now);
            self.take_the_effects();
        }
        panic!("the runtime does not come to rest");
    }

    fn take_the_effects(&mut self) {
        for effect in self.runtime.effects() {
            self.effects.push(effect.clone());
            if let Effect::Ask { question, request } = effect {
                let outcome = self.outcome_of(&request);
                self.runtime.take_the_answer((question, outcome), self.now);
            }
        }
    }

    fn outcome_of(&mut self, request: &TabRequest) -> Outcome {
        if let Some(refusal) = &self.refusal {
            return Outcome::Refused(refusal.clone());
        }
        if let TabRequest::Open { .. } = request {
            let mut view = self.runtime.view().clone();
            view.tabs.push(tab(NEW_TAB));
            self.runtime.set_the_view(view);
            return Outcome::AcceptedWithTab(NEW_TAB);
        }
        Outcome::Accepted
    }

    fn run(&mut self, order: Order) {
        self.runtime.run(order);
        self.settle();
    }

    fn press(&mut self, written: &str) {
        let key = Combination::written(written).unwrap();
        let order = self.runtime.layers().order_of(key).unwrap().clone();
        self.run(order);
    }

    fn requests(&self) -> Vec<TabRequest> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Ask { request, .. } = effect {
                    Some(request.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    fn acts(&self) -> Vec<Act> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Do(act) = effect {
                    Some(act.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    fn notices(&self) -> Vec<String> {
        self.effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Tell(Notice::Happened(text) | Notice::NoTabWasOpened(text)) = effect
                {
                    Some(text.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    fn assert_that_nothing_happened(&self, because: &str) {
        assert_eq!(self.requests(), Vec::new(), "{because}");
        assert_eq!(self.acts(), Vec::new(), "{because}");
        assert_eq!(self.notices(), Vec::<String>::new(), "{because}");
    }
}

fn after(view: View, key: &str) -> World {
    let mut world = World::seeing(view);
    world.press(key);
    world
}

#[test]
fn each_key_of_the_table_is_bound_and_no_other() {
    let world = World::seeing(view_without_a_tab());

    let mut wanted = ["cmd+t", "cmd+o", "cmd+w", KEY_OF_THE_COMMAND_PALETTE]
        .map(str::to_owned)
        .to_vec();
    wanted.extend(KEYS_THAT_ACT_ON_THE_SHOWN_TAB.map(str::to_owned));
    wanted.extend((2..=9).map(|place| format!("cmd+{place}")));
    let bindings = &world.runtime.layers().default.definitions.bindings;
    assert_eq!(bindings.len(), wanted.len());
    for written in wanted {
        let key = Combination::written(&written).unwrap();
        assert!(bindings.iter().any(|held| held.key == key), "{written}");
    }
}

#[test]
fn a_new_tab_runs_claude_code_in_the_home_folder() {
    let world = after(view_without_a_tab(), "cmd+t");

    let ClaudeCommands { start, resume } = claude();
    assert_eq!(
        world.requests(),
        vec![TabRequest::Open {
            folder: "~/".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: command_of(&start),
            resume: Some(command_of(&resume)),
        }]
    );
    assert_eq!(world.acts(), vec![Act::ShowTheNewTab(NEW_TAB)]);
}

#[test]
fn a_new_tab_runs_claude_code_in_the_folder_that_the_user_names() {
    let text = "(set-options! :new-tab-folder \"~/work\")";
    let language = offers::language().unwrap();
    let user = ReadFiles::read(&language, |_| Content::Bytes(text.as_bytes().to_vec()));
    let start = Start::With {
        user: Some(user),
        copy: None,
    };
    let mut world = World::started(view_without_a_tab(), start);

    world.press("cmd+t");

    let ClaudeCommands { start, resume } = claude();
    assert_eq!(
        world.requests(),
        vec![TabRequest::Open {
            folder: "~/work".to_owned(),
            folder_source: FolderSource::TheConfiguration,
            start: command_of(&start),
            resume: Some(command_of(&resume)),
        }]
    );
}

fn item(text: &str, (command, argument): (&str, Option<Data>)) -> MenuEntry {
    MenuEntry::Item {
        text: text.to_owned(),
        order: Order {
            command: command.to_owned(),
            arguments: argument.into_iter().collect(),
        },
    }
}

fn folder((name, path): (&str, &str)) -> MenuEntry {
    let text = format!("{name}  {path}");
    item(&text, ("open-tab-in", Some(Data::Text(path.to_owned()))))
}

fn view_after_tabs_in(folders: &[&str]) -> View {
    View {
        used_folders: folders.iter().map(|path| (*path).to_owned()).collect(),
        ..view_without_a_tab()
    }
}

#[test]
fn the_key_for_the_folders_opens_a_menu_of_those_used_before() {
    let title = || MenuEntry::Title("다른 폴더에서 새 탭".to_owned());
    let another = || item("폴더 고르기…", ("choose-tab-folder", None));
    for (used, entries) in [
        (vec![], vec![title(), another()]),
        (
            vec!["~/work/blog", "~/shop"],
            vec![
                title(),
                folder(("blog", "~/work/blog")),
                folder(("shop", "~/shop")),
                MenuEntry::Line,
                another(),
            ],
        ),
        (
            vec!["~/", "/usr/share", "/"],
            vec![
                title(),
                folder(("홈 폴더", "~/")),
                folder(("share", "/usr/share")),
                folder(("/", "/")),
                MenuEntry::Line,
                another(),
            ],
        ),
    ] {
        let world = after(view_after_tabs_in(&used), "cmd+o");

        let menu = Effect::OpenAMenu {
            entries,
            came_from: CameFrom::Elsewhere,
        };
        assert_eq!(world.effects, [menu], "{used:?}");
    }
}

#[test]
fn a_folder_of_the_menu_opens_a_tab_there_with_the_commands_of_the_configuration() {
    let mut world = World::seeing(view_after_tabs_in(&["~/shop"]));

    world.run(Order {
        command: "open-tab-in".to_owned(),
        arguments: vec![Data::Text("~/shop".to_owned())],
    });

    let ClaudeCommands { start, resume } = claude();
    assert_eq!(
        world.requests(),
        [TabRequest::Open {
            folder: "~/shop".to_owned(),
            folder_source: FolderSource::TheCall,
            start: command_of(&start),
            resume: Some(command_of(&resume)),
        }]
    );
}

#[test]
fn another_folder_is_chosen_in_the_panel_and_opens_a_tab() {
    let mut world = World::seeing(view_without_a_tab());

    world.run(Order {
        command: "choose-tab-folder".to_owned(),
        arguments: Vec::new(),
    });

    let panel = Effect::OpenTheFolderPanel {
        text: "새 탭을 열 폴더를 골라 주세요".to_owned(),
        order: Order {
            command: "open-tab-in".to_owned(),
            arguments: Vec::new(),
        },
    };
    assert_eq!(world.effects, [panel]);
}

fn order(command: &str, folder: Option<&str>) -> Order {
    let folder = folder.map(|folder| Data::Text(folder.to_owned()));
    Order {
        command: command.to_owned(),
        arguments: folder.into_iter().collect(),
    }
}

fn first_start_after(used: &[&str], orders: Vec<Order>) -> World {
    let without_a_file = Start::With {
        user: None,
        copy: None,
    };
    let mut world = World::started(view_after_tabs_in(used), without_a_file);
    let offered = [used, &["~/"]].concat();
    let offered = offered.into_iter().map(str::to_owned).collect();
    world.runtime.set_the_folders_to_start_in(Some(offered));
    world.settle();
    for order in orders {
        world.run(order);
    }
    world
}

fn folders_that_are_offered(world: &World) -> Vec<String> {
    let first_start = world.runtime.trees().of(PartName::FirstStart).unwrap();
    let nodes = first_start.nodes().iter();
    let labels = nodes.filter_map(|node| node.label.clone());
    labels.filter(|label| label.contains(", ")).collect()
}

fn folders_that_are_kept(world: &World) -> Vec<FolderRequest> {
    let effects = world.effects.iter();
    effects
        .filter_map(|effect| {
            if let Effect::AskTheFolder { request, .. } = effect {
                Some(request.clone())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_start_keeps_the_folder_that_the_first_start_shows_as_the_chosen_one() {
    let chooses = |folder| order("choose-start-folder", Some(folder));
    let adds = |folder| order("add-start-folder", Some(folder));
    for (used, orders, chosen) in [
        (&[][..], vec![], ("~/", "홈 폴더, ~/, 고름")),
        (&["~/shop"], vec![], ("~/shop", "shop, ~/shop, 고름")),
        (
            &["~/shop"],
            vec![chooses("~/")],
            ("~/", "홈 폴더, ~/, 고름"),
        ),
        (
            &["~/shop"],
            vec![adds("~/blog")],
            ("~/blog", "blog, ~/blog, 고름"),
        ),
        (
            &["~/shop"],
            vec![adds("~/blog"), chooses("~/shop")],
            ("~/shop", "shop, ~/shop, 고름"),
        ),
    ] {
        let mut world = first_start_after(used, orders);
        let offered = folders_that_are_offered(&world);

        world.run(order("start-in-chosen-folder", None));

        let (folder, label) = chosen;
        let marked = offered.iter().filter(|label| label.ends_with("고름"));
        assert_eq!(marked.collect::<Vec<_>>(), [label], "{offered:?}");
        let kept = FolderRequest::StartIn(folder.to_owned());
        assert_eq!(folders_that_are_kept(&world), [kept], "{offered:?}");
    }
}

#[test]
fn a_folder_of_the_panel_stands_over_the_offered_ones_until_the_next_one() {
    let chooses = |folder| order("choose-start-folder", Some(folder));
    let adds = |folder| order("add-start-folder", Some(folder));
    for (orders, offered) in [
        (
            vec![adds("~/blog")],
            vec!["blog, ~/blog, 고름", "shop, ~/shop", "홈 폴더, ~/"],
        ),
        (
            vec![adds("~/blog"), chooses("~/")],
            vec!["blog, ~/blog", "shop, ~/shop", "홈 폴더, ~/, 고름"],
        ),
        (
            vec![adds("~/blog"), chooses("~/"), adds("/srv")],
            vec!["srv, /srv, 고름", "shop, ~/shop", "홈 폴더, ~/"],
        ),
        (vec![adds("~/")], vec!["shop, ~/shop", "홈 폴더, ~/, 고름"]),
    ] {
        let world = first_start_after(&["~/shop"], orders);

        assert_eq!(folders_that_are_offered(&world), offered);
    }
}

#[test]
fn another_folder_to_start_in_is_chosen_in_the_panel() {
    let world = first_start_after(&[], vec![order("choose-other-start-folder", None)]);

    let panel = Effect::OpenTheFolderPanel {
        text: "Claude를 시작할 폴더를 골라 주세요".to_owned(),
        order: order("add-start-folder", None),
    };
    assert_eq!(world.effects, [panel]);
}

#[test]
fn the_menu_of_a_tab_renames_and_closes_that_tab() {
    let mut world = World::seeing(view_of((3, 1)));
    let third = || Data::Integer(i64::try_from(at_place(3).0).unwrap());

    world.runtime.run_a_click(Order {
        command: "open-tab-menu".to_owned(),
        arguments: vec![third()],
    });
    world.settle();

    let menu = Effect::OpenAMenu {
        entries: vec![
            item("이름 바꾸기", ("rename-tab", Some(third()))),
            item("탭 닫기", ("close-tab", Some(third()))),
        ],
        came_from: CameFrom::AClick,
    };
    assert_eq!(world.effects, [menu]);
}

#[test]
fn a_number_shows_the_tab_at_that_place() {
    for place in 1..=9 {
        let world = after(view_of((11, 10)), &format!("cmd+{place}"));

        assert_eq!(world.acts(), vec![Act::ShowTheTab(at_place(place))]);
    }
}

#[test]
fn a_place_without_a_tab_does_nothing() {
    let world = after(view_of((3, 1)), "cmd+5");

    world.assert_that_nothing_happened("cmd+5");
}

#[test]
fn the_keys_for_the_tab_before_and_after_go_around() {
    for (shown, key, then) in [
        (2, "cmd+shift+[", 1),
        (1, "cmd+shift+[", 3),
        (2, "cmd+shift+]", 3),
        (3, "cmd+shift+]", 1),
    ] {
        let world = after(view_of((3, shown)), key);

        let acts = vec![Act::ShowTheTab(at_place(then))];
        assert_eq!(world.acts(), acts, "{key} on the tab {shown}");
    }
}

fn that_is(status: Status, (condition, is_seen): (Condition, bool)) -> ViewedTab {
    let held = tab(at_place(1));
    ViewedTab {
        tab: Tab {
            last_report_was_seen: is_seen,
            ..held.tab
        },
        condition,
        status: Some(StatusOfATab {
            status,
            kind: None,
            message: None,
        }),
        ..held
    }
}

fn view_of_tabs(tabs: &[ViewedTab], shown: u64) -> View {
    let numbered = (1..).zip(tabs).map(|(place, held)| ViewedTab {
        tab: Tab {
            number: at_place(place),
            ..held.tab.clone()
        },
        ..held.clone()
    });
    View {
        tabs: numbered.collect(),
        ..view_of((0, shown))
    }
}

fn runs_with(status: Status) -> ViewedTab {
    that_is(status, (Condition::Running, false))
}

#[test]
fn the_key_for_the_next_tab_to_check_shows_the_nearest_one_that_asks() {
    let works = || runs_with(Status::Working);
    let waits = || runs_with(Status::Blocked);
    let failed = || runs_with(Status::Error);
    let is_done = || runs_with(Status::Done);
    for (tabs, shown, then) in [
        ([works(), works(), waits(), works()], 1, 3),
        ([works(), works(), failed(), works()], 1, 3),
        ([works(), works(), is_done(), works()], 1, 3),
        ([works(), is_done(), failed(), waits()], 1, 2),
        ([waits(), works(), waits(), waits()], 2, 3),
        ([waits(), works(), waits(), waits()], 3, 4),
        ([waits(), works(), waits(), waits()], 4, 1),
    ] {
        let world = after(view_of_tabs(&tabs, shown), "cmd+shift+u");

        assert_eq!(world.acts(), vec![Act::ShowTheTab(at_place(then))]);
    }
}

#[test]
fn the_key_for_the_next_tab_to_check_passes_over_every_tab_that_asks_for_nothing() {
    let tabs = [
        runs_with(Status::Blocked),
        runs_with(Status::Idle),
        runs_with(Status::Working),
        that_is(Status::Error, (Condition::Ended, true)),
        that_is(Status::Done, (Condition::Running, true)),
    ];
    let world = after(view_of_tabs(&tabs, 1), "cmd+shift+u");

    world.assert_that_nothing_happened("the shown tab alone asks");
}

#[test]
fn the_keys_to_move_move_the_shown_tab_one_place() {
    for (key, place_from_1) in [("cmd+shift+up", 1), ("cmd+shift+down", 3)] {
        let world = after(view_of((3, 2)), key);

        let tab = at_place(2);
        let requests = vec![TabRequest::Move { tab, place_from_1 }];
        assert_eq!(world.requests(), requests, "{key}");
    }
}

#[test]
fn a_tab_at_an_end_is_not_moved_past_it() {
    for (shown, key) in [(1, "cmd+shift+up"), (3, "cmd+shift+down")] {
        let world = after(view_of((3, shown)), key);

        world.assert_that_nothing_happened(key);
    }
}

#[test]
fn the_key_to_rename_edits_the_name_of_the_shown_tab() {
    let world = after(view_of((3, 2)), "cmd+shift+r");

    assert_eq!(world.acts(), vec![Act::EditTheNameOf(at_place(2))]);
}

#[test]
fn the_command_to_rename_takes_the_number_of_a_tab() {
    let mut world = World::seeing(view_of((3, 2)));

    world.run(Order {
        command: "rename-tab".to_owned(),
        arguments: vec![Data::Integer(13)],
    });

    assert_eq!(world.acts(), vec![Act::EditTheNameOf(at_place(3))]);
}

#[test]
fn the_key_of_the_drawer_opens_a_closed_one_and_closes_an_open_one() {
    let closed = after(view_of((3, 2)), "cmd+j");
    let open = after(view_with_an_open_drawer(TerminalOfATab::Agent), "cmd+j");

    assert_eq!(closed.requests(), [TabRequest::OpenDrawer(at_place(2))]);
    assert_eq!(open.requests(), [TabRequest::CloseDrawer(at_place(2))]);
}

#[test]
fn the_keyboard_moves_between_the_agent_and_the_open_drawer() {
    for (from, to) in [
        (TerminalOfATab::Agent, TerminalOfATab::Drawer),
        (TerminalOfATab::Drawer, TerminalOfATab::Agent),
    ] {
        let world = after(view_with_an_open_drawer(from), "cmd+shift+j");

        assert_eq!(world.acts(), vec![Act::GiveTheKeysTo(to)]);
    }
}

#[test]
fn the_keyboard_stays_while_the_drawer_is_closed() {
    let world = after(view_of((3, 2)), "cmd+shift+j");

    world.assert_that_nothing_happened("cmd+shift+j");
}

#[test]
fn the_key_to_close_closes_the_drawer_that_has_the_keyboard() {
    let world = after(view_with_an_open_drawer(TerminalOfATab::Drawer), "cmd+w");

    let requests = vec![TabRequest::CloseDrawer(at_place(2))];
    assert_eq!(world.requests(), requests);
}

#[test]
fn the_key_to_close_closes_the_tab_whose_agent_has_the_keyboard() {
    let world = after(view_with_an_open_drawer(TerminalOfATab::Agent), "cmd+w");

    let tab = at_place(2);
    let is_confirmed = false;
    let requests = vec![TabRequest::Close { tab, is_confirmed }];
    assert_eq!(world.requests(), requests);
}

#[test]
fn the_key_to_close_closes_the_window_without_a_tab() {
    let world = after(view_without_a_tab(), "cmd+w");

    assert_eq!(world.acts(), vec![Act::CloseTheWindow]);
}

#[test]
fn the_command_to_close_takes_the_number_of_a_tab() {
    let mut world = World::seeing(view_with_an_open_drawer(TerminalOfATab::Drawer));

    world.run(Order {
        command: "close-tab".to_owned(),
        arguments: vec![Data::Integer(13)],
    });

    let tab = at_place(3);
    let is_confirmed = false;
    let requests = vec![TabRequest::Close { tab, is_confirmed }];
    assert_eq!(world.requests(), requests);
}

#[test]
fn a_key_that_acts_on_the_shown_tab_does_nothing_without_one() {
    for key in KEYS_THAT_ACT_ON_THE_SHOWN_TAB {
        let world = after(view_without_a_tab(), key);

        world.assert_that_nothing_happened(key);
    }
}

#[test]
fn a_refusal_of_the_holder_is_shown() {
    for key in ["cmd+t", "cmd+shift+up", "cmd+j", "cmd+w"] {
        let view = view_of((3, 2));
        let mut world = World::whose_holder_refuses(view, Refusal::TooManyTabs);

        world.press(key);

        assert_eq!(world.notices().len(), 1, "{key}");
    }
}
