#![cfg(test)]

use std::env::temp_dir;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime};

use hanji_app::configuration::on_disk::{ConfigurationOnDisk, Places};
use hanji_app::drawing::screen::Kind;
use hanji_app::holder::installation::{Installation, Job};
use hanji_app::holder::link::Link;
use hanji_app::session::Session;
use hanji_configuration::pipe::elements::Element;
use hanji_configuration::pipe::order::Order;
use hanji_configuration::pipe::shape::{Area, Point, Size};
use hanji_configuration::pipe::told::{
    Answer, Appearance, Button, Clipboard, Metrics, Modifier, Modifiers, Mouse, MousePhase, Told,
    Wheel, WheelUnit, WindowState,
};
use hanji_configuration::shipped::{ClaudeCommands, Shipped, SourceFile};
use hanji_configuration::view::View;
use hanji_protocol::numbers::{Numbering, TabNumber, TerminalNumber};
use hanji_protocol::row::{Cell, Row, Style};
use hanji_protocol::screen::{
    ChangedRow, Cursor, CursorShape, Mode, Modes, MouseReports, Screen, ScreenInUse, SetModes,
};
use hanji_protocol::tabs::Tab;
use hanji_protocol::terminal::{State, Status, StatusRecord, Terminal};

use crate::earlier_writes::wait_until_the_earlier_writes_are_told;
use crate::holder_of_a_test::{HolderOfATest, VERSION_OF_THE_APP, sequence, terminal};
use crate::macos_of_a_test::MacosOfATest;

pub const NAME_OF_THIS_COMPUTER: &str = "내 맥";
pub const COLUMNS: u16 = 60;
pub const ROWS: u16 = 28;
pub const CORNER_OF_THE_TERMINALS: Point = Point { x: 200.0, y: 30.0 };
pub const CELL: Size = Size {
    width: 10.0,
    height: 20.0,
};
const FONTS_OF_EVERY_MAC: [&str; 2] = ["Menlo", "Apple SD Gothic Neo"];
const MOST_TURNS: usize = 2_000;
pub const LONGEST_WAIT_FOR_THE_ELEMENTS: u64 = 1_000;

pub const CONFIGURATION: &str = r##"
(define-command 'new-tab (lambda () (open-tab)))
(define-command 'close-shown (lambda () (close-tab (get (view) :selected))))
(define-command 'show (lambda (id) (select-tab id)))
(define-command 'rename (lambda (id) (edit-name id)))
(define-command 'rename-shown (lambda () (edit-name (get (view) :selected))))
(define-command 'open-the-drawer (lambda () (open-drawer (get (view) :selected))))
(define-command 'open-the-drawer-of (lambda (id) (open-drawer id)))
(define-command 'close-the-drawer (lambda () (close-drawer (get (view) :selected))))
(define (row-of tab)
  (row :height 20 :hover-background "#334455"
       :on-click (list 'show (get tab :id))
       :on-double-click (list 'rename (get tab :id))
    (text :grow 1 :name-of (get tab :id) (get tab :name))))
(define-part :tab-bar
  (lambda (view) (row (row :width 100 :on-click '(new-tab) (text "더하기")))))
(define-part :agent-list
  (lambda (view) (scroll (map row-of (get view :tabs)))))
(define (words-of-count search)
  (let ((count (get search :count)))
    (cond
      ((not count) "")
      ((zero? count) "없음")
      (else
        (string-append (number->string (get search :place)) "/" (number->string count)
          (if (get search :more) "+" ""))))))
(define-part :find-bar
  (lambda (view search)
    (row :height 40 :background "#abcdef"
      (text :grow 1 :find-field #t (get search :text))
      (text :grow 1 (words-of-count search)))))
(define-part :settings (lambda (view options) (column (text "설정"))))
(bind-key "cmd+t" 'new-tab)
(bind-key "cmd+w" 'close-shown)
(bind-key "cmd+1" 'show 1)
(bind-key "cmd+2" 'show 2)
(bind-key "cmd+3" 'show 3)
(bind-key "cmd+r" 'rename-shown)
(bind-key "cmd+j" 'open-the-drawer)
(bind-key "cmd+k" 'close-the-drawer)
(bind-key "cmd+b" 'open-the-drawer-of 2)
(set-options!
  :new-tab-folder "~/"
  :new-tab-command '("claude")
  :notifications #t
  :font-size 14
  :light-colors (table :background "#fefefe" :foreground "#010101")
  :dark-colors (table :background "#101010" :foreground "#eeeeee"))
"##;

const WINDOW: &str = r"
(define-part :window
  (lambda (view)
    (column
      (tab-bar :height 30)
      (row :grow 1
        (agent-list :width 200)
        (column :grow 1
          (agent-terminal :grow 1)
          (drawer :height (percent 40)))))))
";

pub const CHOSEN_FOLDER: &str = "(set-options! :new-tab-folder \"~/\")\n";

#[derive(Debug)]
pub struct World {
    pub folder: PathBuf,
    pub holder: HolderOfATest,
    pub session: Session,
    pub now: Instant,
    configuration: String,
    arguments: Arguments,
    pub cell_of_the_font: Size,
    pub window: WindowState,
    pub orders: Vec<Order>,
    told_elements: Vec<Element>,
    pub macos: MacosOfATest,
    pub draws: bool,
    pub modes: Modes,
    pub cursor: (u16, u16),
    pub first_row: u64,
    pub numbering: u64,
    number_of_the_fonts: u32,
    last_change: u64,
    last_milliseconds: u64,
}

impl Drop for World {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.folder).unwrap_or_default();
    }
}

fn new_folder() -> PathBuf {
    loop {
        let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let nanoseconds = since.unwrap().as_nanos();
        let folder = temp_dir().join(format!("hj-{}-{nanoseconds:x}", process::id()));
        if fs::create_dir(&folder).is_ok() {
            return folder;
        }
    }
}

pub fn tab(number: u64) -> Tab {
    Tab {
        number: TabNumber(number),
        name: format!("탭 {number}"),
        place: String::new(),
        folder: "~/work".to_owned(),
        agent: TerminalNumber(number * 10),
        drawer: None,
        drawer_is_open: false,
        last_report_was_seen: false,
    }
}

pub fn with_a_drawer(tab: Tab) -> Tab {
    Tab {
        drawer: Some(TerminalNumber(tab.agent.0 + 1)),
        drawer_is_open: true,
        ..tab
    }
}

pub fn tabs(count: u64) -> Vec<Tab> {
    (1..=count).map(tab).collect()
}

pub fn no_modes() -> Modes {
    Modes {
        set: SetModes::default(),
        mouse: MouseReports::None,
        level_of_modify_other_keys: 0,
        keyboard_flags: 0,
    }
}

pub fn modes(set: &[Mode]) -> Modes {
    Modes {
        set: set
            .iter()
            .fold(SetModes::default(), |all, mode| all.with(*mode)),
        ..no_modes()
    }
}

pub fn row_of(text: &str) -> Row {
    let mut row = Row::default();
    for letter in text.chars() {
        if ('가'..='힣').contains(&letter) {
            row.add(Cell::FirstOfTwo(letter), Style::default());
            row.add(Cell::SecondOfTwo, Style::default());
        } else if letter == ' ' {
            row.add(Cell::Empty, Style::default());
        } else {
            row.add(Cell::OneCell(letter), Style::default());
        }
    }
    row
}

pub fn wrapped(text: &str) -> Row {
    Row {
        ends_softly: true,
        ..row_of(text)
    }
}

fn pixels(points: f32, scale: f32) -> u16 {
    (0..u16::MAX)
        .find(|pixels| f32::from(*pixels) >= points * scale)
        .unwrap()
}

fn metrics(number: u32, (cell, scale): (Size, f32)) -> Metrics {
    Metrics {
        number,
        cell,
        width_in_pixels: pixels(cell.width, scale),
        height_in_pixels: pixels(cell.height, scale),
        line_of_macos: 1.25,
        line_of_the_terminal: 1.25,
        families_in_use: FONTS_OF_EVERY_MAC.map(str::to_owned).to_vec(),
    }
}

pub fn cell(column: u16, row: u16) -> Point {
    Point {
        x: CORNER_OF_THE_TERMINALS.x + f32::from(column) * CELL.width + 5.0,
        y: CORNER_OF_THE_TERMINALS.y + f32::from(row) * CELL.height + 10.0,
    }
}

pub fn row_of_the_list(place: u8) -> Point {
    Point {
        x: 50.0,
        y: CORNER_OF_THE_TERMINALS.y + f32::from(place) * 20.0 + 10.0,
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Arguments {
    uses_the_default: bool,
    is_the_quick_terminal: bool,
}

fn session_started_in(
    (folder, arguments): (&Path, Arguments),
    (configuration, job): (&str, Option<Job>),
    now: Instant,
) -> Session {
    let view = View {
        device: NAME_OF_THIS_COMPUTER.to_owned(),
        is_the_quick_terminal: arguments.is_the_quick_terminal,
        ..View::default()
    };
    let shipped = Shipped {
        files: vec![SourceFile {
            name: "init.scm".to_owned(),
            text: configuration.to_owned(),
        }],
        claude: ClaudeCommands::reporting_through("/hanji-holder report"),
    };
    let places = Places::in_the_home(folder);
    let started_with = (places, arguments.uses_the_default);
    wait_until_the_earlier_writes_are_told(folder);
    let configuration = ConfigurationOnDisk::start((shipped, view), started_with, now).unwrap();
    let of_the_holder = folder.join("h");
    let installation = Installation {
        folder: of_the_holder.clone(),
        folder_of_the_programs: folder.join("programs"),
        job,
    };
    let mut link = Link::of(installation, VERSION_OF_THE_APP);
    link.try_to_attach(now);
    let name = NAME_OF_THIS_COMPUTER.to_owned();
    let session = Session::of((configuration, link), (&of_the_holder, name), now);
    if arguments.is_the_quick_terminal {
        session.for_the_quick_terminal()
    } else {
        session
    }
}

impl World {
    pub fn unattached(holder: HolderOfATest, more: &str) -> Self {
        let configuration = format!("{CONFIGURATION}\n{WINDOW}\n{more}");
        Self::described_by(holder, configuration)
    }

    pub fn with_the_window(holder: HolderOfATest, window: &str) -> Self {
        let part = format!("(define-part :window (lambda (view) {window}))");
        let mut world = Self::described_by(holder, format!("{CONFIGURATION}\n{part}"));
        world.begin_the_holder();
        world.show_the_window();
        world
    }

    pub fn with_the_default(holder: HolderOfATest, configuration: &str) -> Self {
        let mut world = Self::described_by(holder, format!("{configuration}\n{WINDOW}"));
        world.begin_the_holder();
        world.show_the_window();
        world
    }

    pub fn unattached_as_shipped(holder: HolderOfATest) -> Self {
        let shipped = Shipped::with_the_default(ClaudeCommands::default());
        Self::unattached_with_the_files(holder, shipped)
    }

    pub fn unattached_with_the_files(holder: HolderOfATest, shipped: Shipped) -> Self {
        let texts: Vec<String> = shipped
            .files
            .into_iter()
            .filter(|file| file.name != "init.scm")
            .map(|file| file.text)
            .collect();
        Self::described_by(holder, texts.join("\n"))
    }

    pub fn as_shipped(holder: HolderOfATest) -> Self {
        let mut world = Self::unattached_as_shipped(holder);
        world.begin_the_holder();
        world.show_the_window();
        world
    }

    fn session_with(&self, job: Option<Job>) -> Session {
        session_started_in(
            (&self.folder, self.arguments),
            (&self.configuration, job),
            self.now,
        )
    }

    pub fn begin_the_session_again(&mut self) {
        self.macos.take_everything_away();
        self.session = self.session_with(None);
    }

    pub fn start_the_app_again(&mut self) {
        self.begin_the_session_again();
        self.show_the_window();
    }

    pub fn begin_the_session_again_with_the_default_configuration(&mut self) {
        self.arguments.uses_the_default = true;
        self.session = self.session_with(None);
    }

    pub fn start_the_app_again_with_the_default_configuration(&mut self) {
        self.begin_the_session_again_with_the_default_configuration();
        self.show_the_window();
    }

    pub fn start_the_app_of_the_quick_terminal(&mut self) {
        self.arguments.is_the_quick_terminal = true;
        self.session = self.session_with(None);
    }

    pub fn use_the_launchctl(&mut self, script: &str) {
        let launchctl = self.folder.join("launchctl");
        let log = self.folder.join("asked");
        let text = format!("#!/bin/sh\necho \"$*\" >> '{}'\n{script}\n", log.display());
        fs::write(&launchctl, text).unwrap();
        fs::set_permissions(&launchctl, Permissions::from_mode(0o700)).unwrap();
        let job = Job {
            launchctl,
            folder_of_the_jobs: self.folder.join("jobs"),
            domain: "gui/501".to_owned(),
        };
        self.session = self.session_with(Some(job));
        self.put_the_program("hanji-holder");
    }

    pub fn take_the_chosen_folder_away(&self) {
        fs::remove_file(self.folder.join(".config/hanji/settings.scm")).unwrap();
    }

    pub fn write_the_configuration_of_the_user(&self, text: &str) {
        let folder = self.folder.join(".config/hanji");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("init.scm"), text).unwrap();
    }

    pub fn log_of_the_configuration(&self) -> String {
        let log = self.folder.join("Library/Logs/hanji/configuration.log");
        fs::read_to_string(log).unwrap()
    }

    pub fn put_the_program(&self, name: &str) {
        fs::write(self.folder.join("programs").join(name), name).unwrap();
    }

    pub fn described_by(holder: HolderOfATest, configuration: String) -> Self {
        let folder = new_folder();
        let of_hanji = folder.join(".config/hanji");
        fs::create_dir_all(&of_hanji).unwrap();
        fs::write(of_hanji.join("settings.scm"), CHOSEN_FOLDER).unwrap();
        Self::in_the_folder(folder, (holder, configuration))
    }

    fn in_the_folder(folder: PathBuf, (holder, configuration): (HolderOfATest, String)) -> Self {
        let now = Instant::now();
        for name in ["h", "programs"] {
            fs::create_dir_all(folder.join(name)).unwrap();
        }
        let arguments = Arguments::default();
        Self {
            session: session_started_in((&folder, arguments), (&configuration, None), now),
            configuration,
            arguments,
            folder,
            holder,
            now,
            cell_of_the_font: CELL,
            window: WindowState {
                size: Size {
                    width: 800.0,
                    height: 600.0,
                },
                scale: 2.0,
                is_active: true,
                is_visible: true,
                is_moving: false,
                appearance: Appearance::Light,
                milliseconds_of_a_double_click: 500,
            },
            orders: Vec::new(),
            told_elements: Vec::new(),
            macos: MacosOfATest::that_allows_everything(),
            draws: true,
            modes: no_modes(),
            cursor: (0, 0),
            first_row: 0,
            numbering: 1,
            number_of_the_fonts: 0,
            last_change: 0,
            last_milliseconds: 0,
        }
    }

    pub fn with(holder: HolderOfATest, more: &str) -> Self {
        let mut world = Self::unattached(holder, more);
        world.begin_the_holder();
        world.show_the_window();
        world
    }

    pub fn of(tabs: Vec<Tab>) -> Self {
        Self::with(HolderOfATest::with(tabs), "")
    }

    pub fn socket(&self) -> PathBuf {
        self.folder.join("h/holder.sock")
    }

    pub fn begin_the_holder(&mut self) {
        let socket = self.socket();
        self.holder.begin(&socket);
    }

    pub fn end_the_holder(&mut self) {
        let socket = self.socket();
        self.holder.end(&socket);
        self.settle();
    }

    pub fn show_the_window(&mut self) {
        self.settle();
        self.tell(Told::Window(self.window));
    }

    pub fn turn(&mut self) -> bool {
        self.session.advance(self.now);
        let orders = self.session.orders_due(self.now);
        let mut did_something = !orders.is_empty();
        for order in &orders {
            if let Order::UseFonts(fonts) = order {
                self.number_of_the_fonts = fonts.number;
                let metrics = metrics(fonts.number, (self.cell_of_the_font, self.window.scale));
                self.session.take(Told::Metrics(metrics), self.now);
            }
            if let Some(allowed) = self.macos.take(order) {
                self.session.take(Told::WhatMacosAllows(allowed), self.now);
            }
            if let Order::ShowElements(elements) = order {
                self.told_elements.clone_from(elements);
            }
            if let Order::Draw { number, .. } = order
                && self.draws
            {
                self.end_the_picture(*number);
            }
        }
        self.orders.extend(orders);
        did_something |= self.holder.advance();
        did_something || self.session.longest_wait(self.now) == Some(Duration::ZERO)
    }

    fn end_the_picture(&mut self, number: u32) {
        let answer = Answer {
            number,
            is_done: true,
        };
        self.session.take(Told::Drawn(answer), self.now);
    }

    pub fn end_the_last_picture(&mut self) {
        let number = self.orders.iter().rev().find_map(|order| {
            if let Order::Draw { number, .. } = order {
                Some(*number)
            } else {
                None
            }
        });
        self.end_the_picture(number.unwrap());
        self.settle();
    }

    pub fn settle(&mut self) {
        for _ in 0..MOST_TURNS {
            if !self.turn() && !self.turn() {
                return;
            }
        }
        panic!("the session goes on without an end");
    }

    pub fn wait(&mut self, milliseconds: u64) {
        self.now += Duration::from_millis(milliseconds);
        self.settle();
    }

    pub fn wait_as_the_app_does(&mut self, milliseconds: u64) {
        let end = self.now + Duration::from_millis(milliseconds);
        while let Some(wait) = self.session.longest_wait(self.now)
            && self.now + wait <= end
        {
            self.now += wait;
            self.settle();
        }
        self.now = end;
    }

    pub fn wait_for_another_program(&mut self, is_done: impl Fn(&Self) -> bool) {
        for _ in 0..200 {
            if is_done(self) {
                return;
            }
            sleep(Duration::from_millis(10));
            self.wait(20);
        }
        panic!("the other program did not end");
    }

    pub fn asked_of_launchctl(&self) -> Vec<String> {
        fs::read_to_string(self.folder.join("asked"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn tell(&mut self, told: Told) {
        self.session.take(told, self.now);
        self.settle();
    }

    pub fn tell_at_once(&mut self, told: Vec<Told>) {
        for told in told {
            self.session.take(told, self.now);
        }
        self.settle();
    }

    pub fn change_the_window(&mut self, change: impl FnOnce(&mut WindowState)) {
        change(&mut self.window);
        let cell_and_scale = (self.cell_of_the_font, self.window.scale);
        self.tell_at_once(vec![
            Told::Window(self.window),
            Told::Metrics(metrics(self.number_of_the_fonts, cell_and_scale)),
        ]);
    }

    pub fn forget(&mut self) {
        self.orders.clear();
        self.holder.heard.clear();
    }

    pub fn forget_the_messages(&mut self) {
        self.holder.heard.clear();
    }

    pub fn notice(&self) -> Option<&str> {
        self.session.app.notices.shown(self.now)
    }

    pub fn area_of_the_notice(&self) -> Option<Area> {
        self.session.app.area_of_the_notice(self.now)
    }

    pub fn address_under_the_pointer(&self) -> Option<&str> {
        let pointed = self.session.app.address_under_the_pointer.as_ref()?;
        Some(pointed.address.as_str())
    }

    pub fn screen_of(&mut self, terminal: u64, rows: Vec<Row>) -> Screen {
        self.last_change += 1;
        let (row, column) = self.cursor;
        Screen {
            terminal: TerminalNumber(terminal),
            sequence: sequence(self.last_change),
            size: hanji_protocol::numbers::Size {
                columns: COLUMNS,
                rows: ROWS,
            },
            in_use: ScreenInUse::Main {
                number_of_the_oldest_row: self.holder.number_of_the_oldest_row,
                number_of_the_first_row: self.first_row,
            },
            numbering: Numbering(self.numbering),
            cursor: Cursor {
                row,
                column,
                is_shown: true,
                shape: CursorShape::OfTheViewer,
                blinks: None,
            },
            modes: self.modes,
            rows: (0..)
                .zip(rows)
                .map(|(place, row)| ChangedRow { place, row })
                .collect(),
            more_follows: false,
        }
    }

    pub fn show(&mut self, terminal: u64, texts: &[&str]) {
        let rows = texts.iter().map(|text| row_of(text)).collect();
        self.show_rows(terminal, rows);
    }

    pub fn show_rows(&mut self, terminal: u64, rows: Vec<Row>) {
        let screen = self.screen_of(terminal, rows);
        self.show_the_screen(screen);
    }

    pub fn show_the_screen(&mut self, screen: Screen) {
        self.holder.show(screen);
        self.settle();
    }

    pub fn write_numbered_rows(&mut self, terminal: u64, rows_of_the_history: u64) {
        let text = |number: u64| format!("row {number}");
        let before = self.first_row;
        for number in before..rows_of_the_history {
            self.holder.history.push(row_of(&text(number)));
        }
        self.first_row = rows_of_the_history;
        let rows = (rows_of_the_history..)
            .take(usize::from(ROWS))
            .map(|number| row_of(&text(number)))
            .collect();
        self.show_rows(terminal, rows);
    }

    pub fn use_modes(&mut self, terminal: u64, modes: Modes) {
        self.modes = modes;
        self.show_rows(terminal, Vec::new());
    }

    pub fn use_the_alternate_screen(&mut self, terminal: u64, (modes, texts): (Modes, &[&str])) {
        self.modes = modes;
        let rows = texts.iter().map(|text| row_of(text)).collect();
        let screen = self.screen_of(terminal, rows);
        self.show_the_screen(Screen {
            in_use: ScreenInUse::Alternate,
            ..screen
        });
    }

    pub fn record() -> StatusRecord {
        StatusRecord {
            id: None,
            status: Status::Idle,
            kind: None,
            progress: None,
            app: None,
            title: None,
            message: None,
            count_at_the_last_report: 1,
            count_at_the_present_status: 1,
        }
    }

    pub fn report(&mut self, number: u64, record: StatusRecord) {
        self.holder.set_the_terminal(Terminal {
            records: vec![record],
            ..terminal(number, State::Running)
        });
        self.settle();
    }

    pub fn tell_the_tabs(&mut self, tabs: Vec<Tab>) {
        self.holder.take_the_tabs(tabs);
        self.settle();
    }

    pub fn area_of_the_terminal(&self, place: usize) -> Area {
        self.session.app.scene.terminals[place].area
    }

    pub fn in_the_drawer(&self, column: u16, row: u16) -> Point {
        let area = self.area_of_the_terminal(1);
        Point {
            x: area.x + f32::from(column) * CELL.width + 5.0,
            y: area.y + f32::from(row) * CELL.height + 10.0,
        }
    }

    pub fn last_elements(&self) -> Vec<String> {
        let told = self.orders.iter().rev().find_map(|order| {
            if let Order::ShowElements(elements) = order {
                Some(elements)
            } else {
                None
            }
        });
        let elements = told.into_iter().flatten();
        elements.map(|element| element.label.clone()).collect()
    }

    pub fn click_the_notice(&mut self) {
        let area = self.area_of_the_notice().unwrap();
        let in_the_box = Point {
            x: area.x + area.width / 2.0,
            y: area.y + area.height / 2.0,
        };
        self.click(1, (in_the_box, &[]));
    }

    pub fn elements(&self) -> &[Element] {
        &self.session.app.scene.elements_of_the_panels
    }

    pub fn told_elements(&self) -> &[Element] {
        &self.told_elements
    }

    pub fn has_told_its_elements(&self) -> bool {
        self.told_elements.starts_with(self.elements())
    }

    pub fn has_told_an_element(&self, label: &str) -> bool {
        self.told_elements
            .iter()
            .any(|element| element.label == label)
    }

    pub fn told_number_of(&self, label: &str) -> u32 {
        let mut told = self.told_elements.iter();
        told.find(|element| element.label == label).unwrap().number
    }

    pub fn press_what_was_told_as(&mut self, label: &str) {
        let number = self.told_number_of(label);
        self.tell(Told::Pressed(number));
    }

    pub fn press_an_element(&mut self, number: u32) {
        if !self.has_told_its_elements() {
            self.wait(LONGEST_WAIT_FOR_THE_ELEMENTS);
        }
        self.tell(Told::Pressed(number));
    }

    pub fn labels(&self) -> Vec<&str> {
        self.elements()
            .iter()
            .map(|element| element.label.as_str())
            .collect()
    }

    pub fn typed(&mut self, terminal: u64) -> String {
        let bytes = self.holder.typed_into(terminal);
        self.holder.heard.clear();
        String::from_utf8(bytes).unwrap()
    }

    pub fn mouse(&mut self, (phase, clicks): (MousePhase, u8), point: Point) -> Mouse {
        self.last_milliseconds += 1_000;
        Mouse {
            phase,
            button: Button::Left,
            clicks,
            modifiers: Modifiers::default(),
            point,
            milliseconds: self.last_milliseconds,
        }
    }

    pub fn press_at(&mut self, clicks: u8, (point, held): (Point, &[Modifier])) {
        let mouse = self.mouse((MousePhase::Press, clicks), point);
        self.tell(Told::Mouse(Mouse {
            modifiers: Modifiers::of(held),
            ..mouse
        }));
    }

    pub fn drag_to(&mut self, (point, held): (Point, &[Modifier])) {
        let mouse = self.mouse((MousePhase::Drag, 1), point);
        self.tell(Told::Mouse(Mouse {
            modifiers: Modifiers::of(held),
            ..mouse
        }));
    }

    pub fn let_go_at(&mut self, clicks: u8, (point, held): (Point, &[Modifier])) {
        let mouse = self.mouse((MousePhase::Release, clicks), point);
        self.tell(Told::Mouse(Mouse {
            modifiers: Modifiers::of(held),
            ..mouse
        }));
    }

    pub fn click(&mut self, clicks: u8, where_and_with: (Point, &[Modifier])) {
        self.press_at(clicks, where_and_with);
        self.let_go_at(clicks, where_and_with);
    }

    pub fn move_to(&mut self, (point, held): (Point, &[Modifier])) {
        let mouse = self.mouse((MousePhase::Motion, 0), point);
        self.tell(Told::Mouse(Mouse {
            modifiers: Modifiers::of(held),
            ..mouse
        }));
    }

    pub fn turn_the_wheel(&mut self, rows_back: f32, (point, held): (Point, &[Modifier])) {
        self.tell(Told::Wheel(Wheel {
            point,
            modifiers: Modifiers::of(held),
            right: 0.0,
            down: rows_back,
            unit: WheelUnit::Lines,
        }));
    }

    pub fn give_the_clipboard(&mut self, holds: Clipboard) {
        let question = self
            .orders
            .iter()
            .rev()
            .find_map(|order| {
                if let Order::ReadTheClipboard { question, .. } = order {
                    Some(*question)
                } else {
                    None
                }
            })
            .unwrap();
        self.tell(Told::Clipboard { question, holds });
    }

    pub fn copied(&self) -> Vec<&str> {
        self.orders
            .iter()
            .filter_map(|order| {
                if let Order::WriteTheClipboard { text, .. } = order {
                    Some(text.as_str())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn has_told(&self, wanted: &Order) -> bool {
        self.orders.contains(wanted)
    }

    pub fn announced(&self) -> Vec<&str> {
        self.orders
            .iter()
            .filter_map(|order| {
                if let Order::Announce(sentence) = order {
                    Some(sentence.as_str())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn rows_shown(&self, place: usize) -> Vec<String> {
        let screen = &self.session.app.scene.terminals[place].screen;
        let columns = screen.dimensions().columns;
        let text_at = |row, column| {
            let (cell, text) = screen.row(row)?.cell(column)?;
            Some(if cell.kind == Kind::Empty { " " } else { text })
        };
        (0..screen.dimensions().rows)
            .map(|row| {
                let texts = (0..columns).filter_map(|column| text_at(row, column));
                texts.collect::<String>().trim_end().to_owned()
            })
            .collect()
    }

    pub fn shown_tab(&self) -> Option<u64> {
        self.session.shown_tab().map(|tab| tab.0)
    }
}
