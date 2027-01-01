#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::net::UnixDatagram;
use std::thread::sleep;
use std::time::{Duration, Instant};

use hanji_app::menus::MenuItem;
use hanji_app::others::Others;
use hanji_app::others::panel::FIRST_NUMBER_OF_THE_PANEL;
use hanji_app::others::press::Chosen;
use hanji_channel::Envelope;
use hanji_configuration::pipe::shape::Point;
use hanji_configuration::pipe::told::Told;
use hanji_configuration::shipped::Shipped;
use hanji_holder::carrier::NetworkWatch;
use hanji_holder::enclave::Enclave;
use hanji_holder::serving::Reach;
use hanji_holder::trusting::{OwnKeys, keys_in};
use hanji_protocol::relay::RelayHost;
use hanji_protocol::trust::FromApp;
use hanji_trust::{Body, DeviceId, GroupId, GroupKind, Record};

use super::certificates::certificates_in;
use super::clocks_of_a_test::{LeadOfTheClocks, clocks, milliseconds, seconds};
use super::device::{Device, Person, approve};
use super::enclave_of_a_test::{EnclaveOfATest, person_with};
use super::far_computer::FarComputer;
use super::late_frames::LateFrames;
use super::named_relays::{NAME_OF_THE_OTHER_RELAY, NAME_OF_THE_RELAY, NamedRelays, way_to};
use super::relay_of_a_test::RelayOfATest;
use super::tampering::{Direction, Tampering};
use super::trust_of_a_test::TrustOfATest;
use crate::first_start::shown::stands;
use crate::holder_of_a_test::HolderOfATest;
use crate::world::{LONGEST_WAIT_FOR_THE_ELEMENTS, NAME_OF_THIS_COMPUTER, World, tabs};

pub const AT_WORK: &str = "회사 맥";
pub const LAPTOP: &str = "집 맥북";
pub const OF_THIS_COMPUTER: &str = "여기 화면";

const PATIENCE: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(1);
const LONGER_THAN_AN_ACKNOWLEDGEMENT_WAITS: Duration = Duration::from_millis(700);
const MOST_QUIET_IN_ONE_STEP: Duration = Duration::from_millis(20);
const LONGER_THAN_A_FRAME_IS_ON_THE_WAY: Duration = Duration::from_millis(50);
const AN_ADDRESS_CAME: [u8; 4] = [0, 0, 5, 0x0c];
const NO_GROUP: GroupId = GroupId::from_bytes([0; 32]);
const FIRST_NUMBER_OF_A_DEVICE: u8 = 50;
const SECONDS_SINCE_THE_FOUNDING: u64 = 60;
const ROWS_OF_ONE_SCROLL: f32 = 5.0;
const ROWS_ABOVE_EVERYTHING: f32 = 1_000.0;
const SCROLLS_OVER_THE_WHOLE_PANEL: usize = 15;
const IN_THE_PANEL: Point = Point { x: 400.0, y: 40.0 };

pub struct WorldWithOthers {
    pub world: World,
    pub trust: TrustOfATest,
    pub relay: RelayOfATest,
    pub other_relay: RelayOfATest,
    named_relays: NamedRelays,
    pub enclave: EnclaveOfATest,
    pub computers: Vec<FarComputer>,
    pub tampering: Tampering,
    reach: Reach,
    network: UnixDatagram,
    lead_of_the_app: Duration,
    lead_of_the_clocks: LeadOfTheClocks,
    stepped_at: Instant,
    quiet_for: Duration,
    pub last_said_to_the_app_at: u64,
    late_to_the_computers: LateFrames,
    late_to_the_app: LateFrames,
}

fn reaches_others(world: &mut World, (name, reach): (&str, &Reach)) -> UnixDatagram {
    let (network, watched) = UnixDatagram::pair().unwrap();
    let watch = NetworkWatch::over(watched.into()).unwrap();
    let others = Others::of(
        (&world.folder.join("h"), name.to_owned()),
        (reach.clone(), Some(watch)),
        world.now,
    );
    world.session.reaches_others_by(others);
    network
}

fn write_the_lines(world: &World, lines: &str) {
    let folder = world.folder.join(".config/hanji");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("hanjirc"), lines).unwrap();
}

pub fn record_founded_by(founder: &Device, (kind, others): (GroupKind, &[&Person])) -> Record {
    let at = seconds() - SECONDS_SINCE_THE_FOUNDING;
    let mut record = founder.founds(kind, at);
    let approvals = others
        .iter()
        .map(|person| founder.states_elsewhere(record.group(), (approve(&person.card), at + 1)))
        .collect();
    record.take(approvals);
    record
}

impl WorldWithOthers {
    pub fn of(names: &[&str]) -> Self {
        Self::beside(HolderOfATest::with(tabs(2)), names)
    }

    pub fn beside(holder: HolderOfATest, names: &[&str]) -> Self {
        let world = World::unattached(holder, "");
        Self::around(world, (names, Some(NAME_OF_THE_RELAY)))
    }

    pub fn with_the_forms(forms: &str, names: &[&str]) -> Self {
        let world = World::unattached(HolderOfATest::with(tabs(2)), forms);
        Self::around(world, (names, Some(NAME_OF_THE_RELAY)))
    }

    pub fn without_a_relay(names: &[&str]) -> Self {
        let world = World::unattached(HolderOfATest::with(tabs(2)), "");
        Self::around(world, (names, None))
    }

    pub fn as_shipped(names: &[&str]) -> Self {
        let world = World::unattached_as_shipped(HolderOfATest::with(tabs(2)));
        Self::around(world, (names, Some(NAME_OF_THE_RELAY)))
    }

    pub fn that_asks_for_the_folder(names: &[&str]) -> Self {
        let world = World::unattached_as_shipped(HolderOfATest::with(tabs(2)));
        world.take_the_chosen_folder_away();
        Self::around(world, (names, Some(NAME_OF_THE_RELAY)))
    }

    pub fn with_the_files(shipped: Shipped, names: &[&str]) -> Self {
        let world = World::unattached_with_the_files(HolderOfATest::with(tabs(2)), shipped);
        Self::around(world, (names, Some(NAME_OF_THE_RELAY)))
    }

    fn around(mut world: World, (names, name_of_the_relay): (&[&str], Option<&str>)) -> Self {
        let lead_of_the_clocks = LeadOfTheClocks::begin();
        let folder = world.folder.clone();
        let of_the_holder = folder.join("h");
        let enclave = EnclaveOfATest::in_folder(&folder);
        let reached = Enclave::reached_by(enclave.program.clone());
        let keys_of_the_app = keys_in(&of_the_holder);
        fs::create_dir_all(keys_of_the_app.parent().unwrap()).unwrap();
        let own = OwnKeys::make(&reached, &keys_of_the_app).unwrap();
        let person = person_with(own.public, NAME_OF_THIS_COMPUTER);
        let devices: Vec<Device> = (FIRST_NUMBER_OF_A_DEVICE..)
            .zip(names)
            .map(|(number, name)| Device::named(name, number))
            .collect();
        let mut trust = TrustOfATest::in_the_folder(&of_the_holder, person.clone());
        if let Some((founder, others)) = devices.split_first() {
            let people: Vec<&Person> = [&person]
                .into_iter()
                .chain(others.iter().map(|device| &device.person))
                .collect();
            trust.personal = Some(record_founded_by(founder, (GroupKind::Personal, &people)));
        }
        let group = trust.personal.as_ref().map_or(NO_GROUP, Record::group);
        let certificates = certificates_in(&folder.join("c"));
        let relay = RelayOfATest::for_the_group(group, certificates.server.clone());
        let other_relay = RelayOfATest::for_the_group(group, certificates.server);
        let named_relays = NamedRelays {
            ports: [
                (NAME_OF_THE_RELAY, relay.port),
                (NAME_OF_THE_OTHER_RELAY, other_relay.port),
            ],
        };
        named_relays.are_verified_by(&certificates.authority);
        if let Some(name) = name_of_the_relay {
            write_the_lines(&world, &format!("set relay {name}"));
        }
        world.begin_the_session_again();
        let reach = Reach {
            enclave: reached,
            clocks: clocks(),
            way_to,
        };
        let computers = devices
            .into_iter()
            .enumerate()
            .map(|(place, device)| {
                let socket = folder.join(format!("f{place}/holder.sock"));
                FarComputer::of(device, (socket, person.card.clone()))
            })
            .collect();
        let mut others = Self {
            network: reaches_others(&mut world, (NAME_OF_THIS_COMPUTER, &reach)),
            stepped_at: world.now,
            quiet_for: Duration::ZERO,
            last_said_to_the_app_at: milliseconds(),
            world,
            trust,
            relay,
            other_relay,
            named_relays,
            enclave,
            computers,
            tampering: Tampering::default(),
            reach,
            lead_of_the_app: Duration::ZERO,
            lead_of_the_clocks,
            late_to_the_computers: LateFrames::default(),
            late_to_the_app: LateFrames::default(),
        };
        others.begins();
        others.trust.heard.clear();
        others
    }

    pub fn adds_a_computer(&mut self, device: Device) {
        let place = self.computers.len();
        let socket = self.world.folder.join(format!("f{place}/holder.sock"));
        let card_of_the_app = self.trust.own.card.clone();
        self.computers
            .push(FarComputer::of(device, (socket, card_of_the_app)));
    }

    pub fn start_the_app_again(&mut self) {
        self.start_the_app_again_as(NAME_OF_THIS_COMPUTER);
    }

    pub fn start_the_app_again_as(&mut self, name_of_this_computer: &str) {
        self.world.begin_the_session_again();
        self.opens_the_window_as(name_of_this_computer);
    }

    pub fn start_the_app_again_with_the_default_configuration(&mut self) {
        self.world
            .begin_the_session_again_with_the_default_configuration();
        self.opens_the_window_as(NAME_OF_THIS_COMPUTER);
    }

    pub fn start_the_app_again_while_nobody_tells_it_of_the_trust(&mut self) {
        self.trust.end();
        self.world.begin_the_session_again();
        self.shows_the_window_as(NAME_OF_THIS_COMPUTER);
    }

    fn shows_the_window_as(&mut self, name_of_this_computer: &str) {
        self.network = reaches_others(&mut self.world, (name_of_this_computer, &self.reach));
        self.world.show_the_window();
    }

    fn opens_the_window_as(&mut self, name_of_this_computer: &str) {
        self.trust.loses_the_app();
        self.shows_the_window_as(name_of_this_computer);
        self.wait_until("the holder of this computer again", |others| {
            others.trust.is_reached()
        });
        self.steps(5);
    }

    pub fn no_longer_trusts_the_authority_of_the_relay(&mut self) {
        let of_another_authority = certificates_in(&self.world.folder.join("c-of-another"));
        self.named_relays
            .are_verified_by(&of_another_authority.authority);
        self.start_the_app_again();
    }

    pub fn write_the_lines_of_the_user(&self, lines: &str) {
        write_the_lines(&self.world, lines);
    }

    pub fn removes_the_files_of_the_person(&mut self) {
        fs::remove_dir_all(self.world.folder.join(".config/hanji")).unwrap();
    }

    fn every_told_relay(&self) -> Vec<Option<RelayHost>> {
        let heard = self.trust.heard.iter();
        heard
            .filter_map(|message| {
                if let FromApp::Relay(relay) = message {
                    Some(relay.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn told_relays_that_differ_from_the_one_before(&self) -> Vec<Option<RelayHost>> {
        let mut told = self.every_told_relay();
        told.dedup();
        told
    }

    pub fn saves_the_lines(&mut self, (lines, name): (&str, Option<&str>)) {
        let before = self.every_told_relay().len();
        let relay = name.and_then(RelayHost::named_by);
        self.write_the_lines_of_the_user(lines);
        self.wait_until("the relay of the saved lines", |others| {
            let told = others.every_told_relay();
            told.len() > before && told.last() == Some(&relay)
        });
    }

    pub fn names_the_relay(&mut self, name: &str) {
        self.saves_the_lines((&format!("set relay {name}"), Some(name)));
    }

    pub fn names_no_relay(&mut self) {
        self.saves_the_lines(("set relay off", None));
    }

    pub fn chooses_the_default_configuration(&mut self) {
        let item = MenuItem::UseTheDefaultConfiguration.number();
        self.world.tell(Told::Chosen(item));
        self.steps(5);
    }

    pub fn the_other_computers_go_over_to_the_other_relay(&mut self) {
        std::mem::swap(&mut self.relay, &mut self.other_relay);
    }

    fn begins(&mut self) {
        self.trust.begin();
        self.world.begin_the_holder();
        self.world.show_the_window();
        self.world.show(10, &[OF_THIS_COMPUTER]);
        self.wait_until("the holder of this computer", |others| {
            let world = &others.world;
            let shows_its_rows = || {
                world
                    .rows_shown(0)
                    .iter()
                    .any(|row| row == OF_THIS_COMPUTER)
            };
            others.trust.is_reached() && (stands(world) || shows_its_rows())
        });
        self.steps(2);
    }

    fn every_clock_goes_on_by(&mut self, time: Duration) {
        self.lead_of_the_app += time;
        self.lead_of_the_clocks.grows_by(time);
        self.quiet_for = Duration::ZERO;
    }

    pub fn time_passes(&mut self, time: Duration) {
        self.every_clock_goes_on_by(time);
        self.steps(2);
    }

    pub fn nobody_talks(&self) -> bool {
        self.quiet_for > LONGER_THAN_AN_ACKNOWLEDGEMENT_WAITS
    }

    pub fn wait_until_nobody_talks(&mut self) {
        self.wait_until("the end of the talk", Self::nobody_talks);
    }

    pub fn time_passes_while_every_end_is_heard(&mut self, time: Duration) {
        self.wait_until_nobody_talks();
        self.every_clock_goes_on_by(time);
        self.relay.pings_every_guest();
        for frame in self.frames_of_the_computers() {
            self.relay.says(&frame);
        }
        self.relay.waits_until_all_is_said();
        sleep(LONGER_THAN_A_FRAME_IS_ON_THE_WAY);
        self.steps(2);
    }

    pub fn every_frame_is_late_by(&mut self, time: Duration) {
        self.late_to_the_computers.by = time;
        self.late_to_the_app.by = time;
    }

    pub fn time_passes_at_a_relay_that_answers(&mut self, time: Duration) {
        self.every_clock_goes_on_by(time);
        self.relay.pings_every_guest();
        self.relay.waits_until_all_is_said();
        sleep(LONGER_THAN_A_FRAME_IS_ON_THE_WAY);
        self.steps(5);
    }

    pub fn this_computer_sleeps_for(&mut self, time: Duration) {
        self.lead_of_the_clocks.grows_by(time);
        self.steps(2);
    }

    pub fn the_network_changes(&mut self) {
        self.network.send(&AN_ADDRESS_CAME).unwrap();
        self.steps(1);
    }

    fn frames_of_the_computers(&mut self) -> Vec<Envelope> {
        self.computers
            .iter_mut()
            .flat_map(|computer| {
                let id = computer.id();
                let frames = computer.advance().into_iter();
                frames.map(move |frame| Envelope::FromAMember(id, frame))
            })
            .collect()
    }

    pub fn step(&mut self) {
        let now = Instant::now();
        self.quiet_for += (now - self.stepped_at).min(MOST_QUIET_IN_ONE_STEP);
        self.stepped_at = now;
        self.trust.advance();
        for envelope in self.other_relay.advance() {
            if let Envelope::ToAMember(device, _) = envelope {
                self.other_relay.says(&Envelope::NotConnected(device));
            }
        }
        let sent = self.tampering.pass(Direction::Input, self.relay.advance());
        let came = self.late_to_the_computers.pass(sent);
        let has_come = !came.is_empty();
        let mut answers = Vec::new();
        for envelope in came {
            if let Envelope::ToAMember(device, content) = envelope {
                answers.extend(self.answer_of(device, &content));
            }
        }
        answers.extend(self.frames_of_the_computers());
        if !answers.is_empty() {
            self.last_said_to_the_app_at = milliseconds();
        }
        if has_come || !answers.is_empty() {
            self.quiet_for = Duration::ZERO;
        }
        let answers = self.tampering.pass(Direction::Output, answers);
        for answer in &self.late_to_the_app.pass(answers) {
            self.relay.says(answer);
        }
        self.world.now = Instant::now() + self.lead_of_the_app;
        self.world.turn();
    }

    fn answer_of(&mut self, device: DeviceId, content: &[u8]) -> Option<Envelope> {
        let called = self.computers.iter_mut().find(|computer| {
            computer.id() == device
                && computer.answering != super::far_computer::Answering::IsNotConnected
        });
        match called {
            Some(computer) => computer
                .receive(content)
                .map(|answer| Envelope::FromAMember(device, answer)),
            None => Some(Envelope::NotConnected(device)),
        }
    }

    pub fn steps(&mut self, count: usize) {
        for _ in 0..count {
            self.step();
            sleep(PAUSE);
        }
    }

    pub fn wait_until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let began = Instant::now();
        while !is_so(self) {
            assert!(
                began.elapsed() < PATIENCE,
                "waited for {what}; the notice is {:?}",
                self.world.notice()
            );
            self.steps(1);
        }
    }

    pub fn wait_for_the_notice(&mut self, text: &str) {
        self.wait_until(text, |others| others.world.notice() == Some(text));
    }

    pub fn device(&self, name: &str) -> DeviceId {
        self.computer(name).id()
    }

    pub fn computer(&self, name: &str) -> &FarComputer {
        let mut computers = self.computers.iter();
        computers
            .find(|computer| computer.device.card().name() == name)
            .unwrap()
    }

    pub fn computer_mut(&mut self, name: &str) -> &mut FarComputer {
        let mut computers = self.computers.iter_mut();
        computers
            .find(|computer| computer.device.card().name() == name)
            .unwrap()
    }

    pub fn puts_a_screen(&mut self, name: &str, (terminal, texts): (u64, &[&str])) {
        let rows = texts
            .iter()
            .map(|text| crate::world::row_of(text))
            .collect();
        let screen = self.world.screen_of(terminal, rows);
        self.computer_mut(name).holder.show(screen);
    }

    pub fn open_the_list(&mut self) {
        let item = MenuItem::ChooseTheComputer.number();
        self.world.tell(Told::Chosen(item));
    }

    fn numbered_labels(&mut self) -> BTreeMap<u32, String> {
        let here: (Point, &[_]) = (IN_THE_PANEL, &[]);
        self.world.turn_the_wheel(ROWS_ABOVE_EVERYTHING, here);
        let mut labels = BTreeMap::new();
        for _ in 0..SCROLLS_OVER_THE_WHOLE_PANEL {
            let elements = self.world.elements().iter();
            labels.extend(
                elements
                    .filter(|element| element.number > FIRST_NUMBER_OF_THE_PANEL)
                    .map(|element| (element.number, element.label.clone())),
            );
            self.world.turn_the_wheel(-ROWS_OF_ONE_SCROLL, here);
        }
        labels
    }

    pub fn panel(&mut self) -> Vec<String> {
        self.numbered_labels().into_values().collect()
    }

    pub fn panel_shows(&mut self, text: &str) -> bool {
        self.panel().iter().any(|label| label == text)
    }

    pub fn press(&mut self, label: &str) {
        self.press_beside("", label);
    }

    pub fn lets_the_elements_be_told(&mut self) {
        let time = Duration::from_millis(LONGEST_WAIT_FOR_THE_ELEMENTS);
        self.every_clock_goes_on_by(time);
        self.world.now = Instant::now() + self.lead_of_the_app;
        self.world.settle();
        assert!(self.world.has_told_its_elements());
    }

    fn press_an_element(&mut self, number: u32) {
        if !self.world.has_told_its_elements() {
            self.lets_the_elements_be_told();
        }
        self.world.tell(Told::Pressed(number));
    }

    pub fn press_beside(&mut self, row: &str, label: &str) {
        let labels = self.numbered_labels();
        let mut from_the_row = labels.iter().skip_while(|(_, held)| !held.starts_with(row));
        let number = from_the_row
            .find(|(_, held)| *held == label)
            .map(|(number, _)| *number);
        let Some(number) = number else {
            panic!("no {label} beside {row} in {labels:?}");
        };
        self.press_an_element(number);
    }

    pub fn press_below_the_rows(&mut self, label: &str) {
        let labels = self.numbered_labels();
        let mut from_the_end = labels.iter().rev();
        let number = from_the_end
            .find(|(_, held)| *held == label)
            .map(|(number, _)| *number);
        let Some(number) = number else {
            panic!("no {label} in {labels:?}");
        };
        self.press_an_element(number);
    }

    pub fn choose(&mut self, name: &str) {
        self.open_the_list();
        let with_notes = format!("{name}. ");
        let labels = self.panel();
        let row = labels
            .iter()
            .find(|label| *label == name || label.starts_with(&with_notes));
        let Some(row) = row else {
            panic!("no {name} in {labels:?}");
        };
        self.press(row);
    }

    pub fn choose_this_computer(&mut self) {
        self.choose("이 컴퓨터");
    }

    pub fn shows(&self, name: &str) -> bool {
        self.world.session.shown_computer() == Chosen::Another(self.device(name))
    }

    pub fn attach_to(&mut self, name: &str) {
        self.puts_a_screen(name, (10, &[name]));
        self.choose(name);
        self.wait_until("the other computer", |others| {
            others.shows(name) && others.world.rows_shown(0).iter().any(|row| row == name)
        });
    }

    pub fn cut_every_connection(&mut self) {
        self.relay.cuts_everything();
        for computer in &mut self.computers {
            computer.loses_its_line();
        }
    }

    pub fn act_until_done(&mut self) {
        let before = self.trust.acts.len();
        self.wait_until("an act at the holder of this computer", |others| {
            others.trust.acts.len() > before
        });
        self.steps(3);
    }

    pub fn states(&mut self, name: &str, body: Body) {
        self.states_while_the_time_stands(name, body);
        self.steps(2);
    }

    pub fn states_while_the_time_stands(&mut self, name: &str, body: Body) {
        let group = self.trust.personal.as_ref().unwrap().group();
        let signer = &self.computer(name).device;
        let statement = signer.states_elsewhere(group, (body, seconds()));
        self.trust.personal.as_mut().unwrap().take(vec![statement]);
        self.trust.tell_everything();
        self.trust.advance();
        self.world.settle();
    }
}
