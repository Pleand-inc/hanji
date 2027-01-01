use std::time::{Duration, Instant};

use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::shape::{Area, Point};
use hanji_configuration::pipe::told::{Key, Modifier};
use hanji_configuration::view::TerminalOfATab;
use hanji_system::Interests;
use hanji_trust::DeviceId;

use crate::announcing::Announcing;
use crate::holder::far::Far;
use crate::holder::link::{Happened, Link};
use crate::holder::shown::{FarHolder, ShownHolder};
use crate::menus::MenuItem;
use crate::notices::LastingState;
use crate::others::Others;
use crate::others::news::{FromHeld, HeldNumber, News};
use crate::others::panel::OfTheWindow;
use crate::others::placed_panel::PlacedPanel;
use crate::others::press::{Chosen, FromThePanel, Press};
use crate::others::texts::INPUT_MAY_BE_LOST;
use crate::others::why_not::{WhyNot, text_since};
use crate::own_look::Touch;
use crate::session::Session;
use crate::session::arriving::{Arriving, NotArrived};
use crate::session::reporting::colours_of;
use crate::without_a_holder::Reason;

const QUESTIONS_MAY_OPEN_BEHIND_THE_WINDOW: bool = cfg!(windows);
const TIME_BETWEEN_TWO_TEXTS_OF_A_CUT: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct CutOff {
    since: Instant,
    why: Option<WhyNot>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) struct InputOfTheCut {
    may_be_lost: bool,
    was_dropped: bool,
    pub(super) is_asked_about: bool,
}

#[derive(Debug)]
pub(super) struct OtherComputers {
    others: Option<Others>,
    anew: Link,
    arriving: Option<Arriving>,
    cut: Option<CutOff>,
    pub(super) input: InputOfTheCut,
    is_closed: bool,
    asks_the_person: bool,
}

impl OtherComputers {
    pub(super) fn beside(anew: Link) -> Self {
        Self {
            others: None,
            anew,
            arriving: None,
            cut: None,
            input: InputOfTheCut::default(),
            is_closed: false,
            asks_the_person: false,
        }
    }

    pub(super) const fn others(&self) -> Option<&Others> {
        self.others.as_ref()
    }

    pub(super) const fn others_mut(&mut self) -> Option<&mut Others> {
        self.others.as_mut()
    }

    pub(super) fn note_dropped_input(&mut self) {
        self.input.was_dropped = true;
    }

    pub(super) fn has_an_open_panel(&self) -> bool {
        self.others.as_ref().is_some_and(Others::is_open)
    }

    pub(super) fn has_a_field(&self) -> bool {
        self.others.as_ref().is_some_and(Others::has_a_field)
    }

    pub(super) fn insert(&mut self, text: &str) {
        if let Some(others) = &mut self.others {
            others.insert(text);
        }
    }

    pub(super) fn compose(&mut self, text: &str) {
        if let Some(others) = &mut self.others {
            others.compose(text);
        }
    }

    pub(super) fn interests(&self) -> Interests {
        let mut interests = Interests::default();
        if let Some(others) = &self.others {
            interests.extend(others.interests());
        }
        if let Some(arriving) = &self.arriving {
            interests.extend(arriving.link.interests());
        }
        interests
    }

    pub(super) fn next_change(&self, now: Instant) -> Option<Instant> {
        let of_the_text = self.cut.map(|cut| {
            let minutes = now.saturating_duration_since(cut.since).as_secs()
                / TIME_BETWEEN_TWO_TEXTS_OF_A_CUT.as_secs();
            let next = u32::try_from(minutes + 1).unwrap_or(u32::MAX);
            cut.since + TIME_BETWEEN_TWO_TEXTS_OF_A_CUT.saturating_mul(next)
        });
        [
            self.others
                .as_ref()
                .and_then(|others| others.next_change(now)),
            self.arriving
                .as_ref()
                .and_then(|arriving| arriving.link.next_change()),
            self.arriving.as_ref().map(|arriving| arriving.gives_up_at),
            of_the_text,
        ]
        .into_iter()
        .flatten()
        .min()
    }
}

impl Session {
    pub fn reaches_others_by(&mut self, mut others: Others) {
        others.begin_with_the_relay(self.configuration.relay().cloned());
        self.elsewhere.others = Some(others);
    }

    pub(super) fn go_over_the_relay_of_the_person(&mut self) {
        let relay = self.configuration.relay().cloned();
        let was_missed = relay.is_some()
            && self
                .elsewhere
                .cut
                .is_some_and(|cut| cut.why == Some(WhyNot::RelayNotNamed));
        if let Some(others) = self.elsewhere.others_mut() {
            others.a_configuration_names(relay);
        }
        if was_missed {
            self.open_the_shown_one_again();
        }
    }

    #[must_use]
    pub fn shown_computer(&self) -> Chosen {
        self.link.chosen()
    }

    pub(super) fn shows_this_computer(&self) -> bool {
        self.link.chosen() == Chosen::ThisComputer
    }

    pub(super) fn name_of_the_shown_computer(&self) -> String {
        match self.link.chosen() {
            Chosen::ThisComputer => self.name_of_this_computer.clone(),
            Chosen::Another(device) => self.name_of_another(device),
        }
    }

    fn name_of_another(&self, device: DeviceId) -> String {
        self.elsewhere
            .others()
            .map_or_default(|others| others.name_of(device))
    }

    pub(super) fn placed_panel(&self) -> Option<PlacedPanel> {
        self.panel_touched_at(None)
    }

    pub(super) fn panel_touched_at(&self, touched: Option<(u32, Touch)>) -> Option<PlacedPanel> {
        let others = self.elsewhere.others()?;
        let panel = others.panel(OfTheWindow {
            shown: self.link.chosen(),
            is_cut: self.elsewhere.cut.is_some(),
        })?;
        let window = Area::at_the_origin(self.app.window()?.size);
        let line = self.app.fonts.height_of_a_line_of_macos(1.0)?;
        let look = (line, &self.app.colors()?, touched);
        Some(panel.within((window, others.scrolled()), look))
    }

    pub(super) fn is_in_the_panel(&self, point: Point) -> bool {
        self.placed_panel().is_some_and(|panel| panel.holds(point))
    }

    pub(super) fn open_the_list_of_computers(&mut self) {
        self.end_the_composition();
        self.close_the_field();
        self.close_the_find_bar();
        if let Some(others) = self.elsewhere.others_mut() {
            others.open_the_list();
        }
    }

    pub(super) fn scroll_the_panel(&mut self, down: f32) {
        let furthest = self
            .placed_panel()
            .map_or(0.0, |panel| panel.furthest_scroll());
        if let Some(others) = self.elsewhere.others_mut() {
            others.scroll((down, furthest));
        }
    }

    pub(super) fn press_a_key_in_the_panel(&mut self, key: &Key) {
        if key.modifiers.hold(Modifier::Command) {
            if let Some(item) = MenuItem::at(key) {
                self.choose(item);
            }
            return;
        }
        let told = self
            .elsewhere
            .others_mut()
            .and_then(|others| others.press_a_key(key));
        self.take_from_the_panel(told);
    }

    pub(super) fn offers(&self, press: Press) -> bool {
        self.placed_panel().is_some_and(|panel| panel.offers(press))
    }

    pub(super) fn press_in_the_panel(&mut self, number: u32) {
        let press = self.placed_panel().and_then(|panel| panel.press_of(number));
        if let Some(press) = press {
            self.press_for_the_others(press);
        }
    }

    pub fn press_for_the_others(&mut self, press: Press) {
        let told = self
            .elsewhere
            .others_mut()
            .and_then(|others| others.press(press));
        self.take_from_the_panel(told);
    }

    fn take_from_the_panel(&mut self, told: Option<FromThePanel>) {
        match told {
            Some(FromThePanel::Chose(chosen)) => self.choose_the_computer(chosen),
            Some(FromThePanel::ConnectAgain) => self.open_the_shown_one_again(),
            Some(FromThePanel::Copied(text)) => self.write_the_clipboard(text),
            None => {}
        }
    }

    pub fn choose_the_computer(&mut self, chosen: Chosen) {
        self.give_up_the_arriving();
        if chosen == self.link.chosen() {
            if self.elsewhere.cut.is_some()
                && let Some(others) = self.elsewhere.others_mut()
            {
                others.try_at_once();
            }
            self.open_the_shown_one_again();
            return;
        }
        let link = match chosen {
            Chosen::ThisComputer => {
                let mut link = self.elsewhere.anew.anew();
                link.try_to_attach(self.now);
                ShownHolder::OfThisComputer(Box::new(link))
            }
            Chosen::Another(device) => {
                let called = match self.elsewhere.others_mut() {
                    Some(others) => others.call(device),
                    None => return,
                };
                match called {
                    Ok(number) => ShownHolder::OfAnother(Box::new(FarHolder {
                        number,
                        device,
                        far: Far::of(self.elsewhere.anew.version()),
                    })),
                    Err(why) => {
                        let text = why.text(&self.name_of_another(device));
                        self.app.notices.tell_what_happened(text, self.now);
                        return;
                    }
                }
            }
        };
        self.elsewhere.arriving = Some(Arriving::over(link, self.now));
    }

    fn open_the_shown_one_again(&mut self) {
        let Some(number) = self.link.number().filter(|_| self.elsewhere.cut.is_some()) else {
            return;
        };
        if let Some(cut) = &mut self.elsewhere.cut {
            cut.why = None;
        }
        let is_ended = self
            .elsewhere
            .others()
            .is_some_and(|others| !others.holds(number));
        if is_ended {
            self.call_the_shown_one_anew();
        }
    }

    fn call_the_shown_one_anew(&mut self) {
        let (Some(other), Some(others)) = (self.link.far(), self.elsewhere.others.as_mut()) else {
            return;
        };
        match others.call(other.device) {
            Ok(number) => {
                others.keep(number);
                other.number = number;
            }
            Err(why) => {
                if let Some(cut) = &mut self.elsewhere.cut {
                    cut.why = Some(why);
                } else {
                    self.elsewhere.cut = Some(CutOff {
                        since: self.now,
                        why: Some(why),
                    });
                }
            }
        }
    }

    fn give_up_the_arriving(&mut self) {
        let Some(arriving) = self.elsewhere.arriving.take() else {
            return;
        };
        if let (Some(number), Some(others)) = (arriving.link.number(), self.elsewhere.others_mut())
        {
            others.leave(number);
        }
    }

    fn version_agreed_with_this_computer(&self) -> Option<u16> {
        let arriving = self.elsewhere.arriving.as_ref();
        self.link
            .version_agreed_with_this_computer()
            .or_else(|| arriving?.link.version_agreed_with_this_computer())
    }

    pub(super) fn advance_the_others(&mut self) {
        let agreed = self.version_agreed_with_this_computer();
        let news = self.elsewhere.others.as_mut().map_or_default(|others| {
            if let Some(version) = agreed {
                others.the_holder_speaks(version);
            }
            others.advance(self.now)
        });
        for one in news {
            match one {
                News::Happened(text) => self.app.notices.tell_what_happened(text, self.now),
                News::Of(number, told) => self.take_from_a_channel(number, told),
            }
        }
        self.open_the_channel_of_the_window_again();
        self.advance_the_arriving();
        self.tell_what_lasts_of_the_others();
        self.tell_the_window_of_a_question();
    }

    fn tell_the_window_of_a_question(&mut self) {
        let asks = self
            .elsewhere
            .others()
            .is_some_and(|others| others.question_to_the_person().is_some());
        let before = std::mem::replace(&mut self.elsewhere.asks_the_person, asks);
        if QUESTIONS_MAY_OPEN_BEHIND_THE_WINDOW && asks != before {
            self.orders.push(Order::Act(if asks {
                Act::BringQuestionsToTheFront
            } else {
                Act::LeaveQuestionsWhereTheyAre
            }));
        }
    }

    fn take_from_a_channel(&mut self, number: HeldNumber, told: FromHeld) {
        if self.link.number() == Some(number) {
            self.take_from_the_shown_channel(told);
            return;
        }
        let Some(arriving) = &mut self.elsewhere.arriving else {
            return;
        };
        let Some(other) = arriving.link.far().filter(|other| other.number == number) else {
            return;
        };
        let happened = match told {
            FromHeld::IsOpen => {
                other.far.the_channel_is_open();
                Vec::new()
            }
            FromHeld::Came(bytes) => other.far.hear(&bytes),
            FromHeld::IsHandedOver => other.far.the_channel_is_gone(),
            FromHeld::Statements(_) => Vec::new(),
            FromHeld::IsCut(why) => {
                self.did_not_arrive(why.unwrap_or(WhyNot::NotConnected));
                return;
            }
            FromHeld::IsEnded(why) => {
                self.did_not_arrive(why);
                return;
            }
        };
        let refused = other.far.why_it_was_refused();
        if let Some(why) = refused.as_ref().and_then(WhyNot::of_the_holder) {
            self.did_not_arrive(why);
            return;
        }
        self.take_for_the_arriving(happened);
    }

    fn did_not_arrive(&mut self, why: WhyNot) {
        let device = match self
            .elsewhere
            .arriving
            .as_ref()
            .map(|arriving| arriving.link.chosen())
        {
            Some(Chosen::Another(device)) => device,
            Some(Chosen::ThisComputer) | None => return,
        };
        self.give_up_the_arriving();
        let text = why.text(&self.name_of_another(device));
        self.app.notices.tell_what_happened(text, self.now);
    }

    fn take_for_the_arriving(&mut self, happened: Vec<Happened>) {
        for one in happened {
            let Some(arriving) = &mut self.elsewhere.arriving else {
                return;
            };
            match arriving.take(one) {
                Ok(()) => {}
                Err(NotArrived::WasCut) => self.did_not_arrive(WhyNot::NotConnected),
                Err(NotArrived::CannotBeUsed(text)) => {
                    self.give_up_the_arriving();
                    self.app.notices.tell_what_happened(text, self.now);
                }
            }
        }
    }

    fn advance_the_arriving(&mut self) {
        let Some(arriving) = &mut self.elsewhere.arriving else {
            return;
        };
        let happened = arriving.link.advance(self.now);
        self.take_for_the_arriving(happened);
        let last_tab = self.last_tab.number();
        let Some(arriving) = &mut self.elsewhere.arriving else {
            return;
        };
        if arriving.link.chosen() == Chosen::ThisComputer {
            arriving.prefers(last_tab);
        }
        self.ask_the_arriving_for_its_screens();
        let Some(arriving) = &self.elsewhere.arriving else {
            return;
        };
        if arriving.is_there() {
            if let Some(arriving) = self.elsewhere.arriving.take() {
                self.change_to(arriving);
            }
        } else if self.now >= arriving.gives_up_at {
            match arriving.link.chosen() {
                Chosen::Another(_) => self.did_not_arrive(WhyNot::NotConnected),
                Chosen::ThisComputer => {
                    self.give_up_the_arriving();
                    let text = Reason::HolderNotStarted.text().to_owned();
                    self.app.notices.tell_what_happened(text, self.now);
                }
            }
        }
    }

    fn ask_the_arriving_for_its_screens(&mut self) {
        let Some(terminals) = self
            .elsewhere
            .arriving
            .as_ref()
            .and_then(Arriving::terminals_to_show)
        else {
            return;
        };
        let Some(colours) = self.app.colors().as_ref().map(colours_of) else {
            return;
        };
        let has_a_drawer = terminals
            .iter()
            .any(|(which, _)| *which == TerminalOfATab::Drawer);
        let rooms = terminals
            .iter()
            .map(|(which, terminal)| Some((*terminal, self.room_for(*which, has_a_drawer)?)))
            .collect::<Option<Vec<_>>>();
        if let (Some(rooms), Some(arriving)) = (rooms, &mut self.elsewhere.arriving) {
            arriving.ask_for_the_screens((rooms, colours));
        }
    }

    fn change_to(&mut self, arriving: Arriving) {
        self.close_what_is_open();
        self.close_every_question();
        self.close_the_field();
        self.close_the_find_bar();
        self.close_the_settings();
        self.end_the_composition();
        self.release_every_key();
        self.take_the_focus_from_the_programs();
        self.give_the_channel_what_is_to_send();
        let mut before = std::mem::replace(&mut self.link, arriving.link);
        drop(before.advance(self.now));
        if let (Some(number), Some(others)) = (before.number(), self.elsewhere.others_mut()) {
            others.leave(number);
        }
        if let (Some(number), Some(others)) = (self.link.number(), self.elsewhere.others_mut()) {
            others.keep(number);
        }
        self.computer = arriving.computer;
        self.asked.clear();
        self.shown = None;
        self.why_no_tab_was_opened = None;
        self.place_of_the_shown = None;
        self.tabs_with_the_keys_in_the_drawer.clear();
        self.agents_started_as_shown.clear();
        self.selection = None;
        self.copying = None;
        self.typing.forget_the_terminals();
        self.pointing.forget_the_terminals();
        self.reported.shows_what_arrived(
            (arriving.rooms.unwrap_or_default(), arriving.colours),
            (arriving.has_to_take, self.now),
        );
        self.announcing = Announcing::default();
        self.moments.begin_with_what_asks_already();
        self.attention.begin_with_other_tabs();
        self.is_lost = false;
        self.left_to_begin.starts_every_agent = self.shows_this_computer();
        self.is_no_longer_cut();
        self.elsewhere.input.was_dropped = false;
        self.elsewhere.input.may_be_lost = false;
        self.app.holder_was_reached();
        for state in [LastingState::HolderLost, LastingState::TabsNotSaved] {
            self.app.notices.tell_that_it_ended(state);
        }
        if let Some(tab) = arriving.shown {
            self.show_the_tab(tab);
        }
        self.keep_a_tab_shown();
        let view = self.view();
        self.configuration.runtime.window_changed_the_computer(view);
        self.await_no_answer();
        self.laid_out.waits_for_the_trees = true;
        for told in arriving.told_beside {
            self.take_what_happened(Happened::Told(told));
        }
    }

    fn take_from_the_shown_channel(&mut self, told: FromHeld) {
        if self.elsewhere.is_closed {
            return;
        }
        let Some(other) = self.link.far() else {
            return;
        };
        let number = other.number;
        let happened = match told {
            FromHeld::IsOpen => {
                other.far.the_channel_is_open();
                Vec::new()
            }
            FromHeld::Came(bytes) => other.far.hear(&bytes),
            FromHeld::IsHandedOver => {
                let lost = other.far.the_channel_is_gone();
                if !lost.is_empty() {
                    self.note_the_cut(None);
                }
                lost
            }
            FromHeld::Statements(_) => Vec::new(),
            FromHeld::IsCut(why) => {
                self.is_cut_off(why);
                return;
            }
            FromHeld::IsEnded(why) => {
                self.is_cut_off(Some(why));
                return;
            }
        };
        let refused = self
            .link
            .far()
            .and_then(|other| other.far.why_it_was_refused());
        for one in happened {
            self.take_what_happened(one);
        }
        if let Some(why) = refused.as_ref().and_then(WhyNot::of_the_holder) {
            self.is_cut_off(Some(why));
            if let Some(others) = self.elsewhere.others_mut() {
                others.leave(number);
            }
        }
    }

    fn is_cut_off(&mut self, why: Option<WhyNot>) {
        let Some(other) = self.link.far() else {
            return;
        };
        let number = other.number;
        let has_sent_input = other.far.may_have_lost_input();
        let mut happened = other.far.the_channel_is_gone();
        if happened.is_empty() {
            happened = other.far.note_that_the_handover_failed();
        }
        let lacks_an_acknowledgement = self
            .elsewhere
            .others()
            .is_some_and(|others| others.lacks_an_acknowledgement(number));
        self.elsewhere.input.may_be_lost |= has_sent_input && lacks_an_acknowledgement;
        for one in happened {
            self.take_what_happened(one);
        }
        self.note_the_cut(why);
    }

    fn note_the_cut(&mut self, why: Option<WhyNot>) {
        let since = self.elsewhere.cut.map_or(self.now, |cut| cut.since);
        let before = self.elsewhere.cut.and_then(|cut| cut.why);
        self.elsewhere.cut = Some(CutOff {
            since,
            why: why.or(before),
        });
    }

    pub(super) fn is_attached_again(&mut self) {
        self.is_no_longer_cut();
        let was_dropped = std::mem::take(&mut self.elsewhere.input.was_dropped);
        if std::mem::take(&mut self.elsewhere.input.may_be_lost) {
            self.app
                .notices
                .tell_what_happened(INPUT_MAY_BE_LOST.to_owned(), self.now);
        }
        self.elsewhere.input.is_asked_about |= was_dropped;
    }

    fn is_no_longer_cut(&mut self) {
        self.elsewhere.cut = None;
        self.app
            .notices
            .tell_that_it_ended(LastingState::AnotherComputerCut);
    }

    fn open_the_channel_of_the_window_again(&mut self) {
        let is_visible = self.app.window().is_some_and(|window| window.is_visible);
        if self.elsewhere.is_closed && is_visible {
            self.elsewhere.is_closed = false;
            self.call_the_shown_one_anew();
        }
    }

    pub(super) fn end_the_channel_of_the_closed_window(&mut self) {
        self.give_up_the_arriving();
        let Some(number) = self.link.number() else {
            return;
        };
        self.elsewhere.is_closed = true;
        if let Some(others) = self.elsewhere.others_mut() {
            others.leave(number);
        }
        self.is_no_longer_cut();
        let happened = self
            .link
            .far()
            .map_or_default(|other| other.far.the_channel_is_gone());
        for one in happened {
            self.take_what_happened(one);
        }
    }

    pub(super) fn give_the_channel_what_is_to_send(&mut self) {
        let Some(others) = self.elsewhere.others.as_mut() else {
            return;
        };
        let arriving = self
            .elsewhere
            .arriving
            .as_mut()
            .and_then(|arriving| arriving.link.far());
        for other in self.link.far().into_iter().chain(arriving) {
            let bytes = other.far.bytes_for_the_channel();
            if !bytes.is_empty() {
                others.write(other.number, &bytes);
            }
            if others.has_to_go_over(other.number) && other.far.may_go_over() {
                other.far.goes_over();
                others.go_over(other.number);
            }
        }
        others.send_the_frames();
    }

    fn tell_what_lasts_of_the_others(&mut self) {
        let lasting = self.elsewhere.others().map_or_default(Others::lasting);
        for (state, text) in lasting {
            match text {
                Some(text) => self.app.notices.tell_that_it_lasts(state, text),
                None => self.app.notices.tell_that_it_ended(state),
            }
        }
        let Some(cut) = self.elsewhere.cut else {
            return;
        };
        let name = self.name_of_the_shown_computer();
        let milliseconds = self.now.saturating_duration_since(cut.since).as_millis();
        let why = if self.configuration.relay().is_some() {
            cut.why
        } else {
            Some(WhyNot::RelayNotNamed)
        };
        let text = match why.filter(|why| why.stands_in_the_place_of_the_time()) {
            Some(why) => why.text(&name),
            None => text_since(&name, u64::try_from(milliseconds).unwrap_or(u64::MAX)),
        };
        self.app
            .notices
            .tell_that_it_lasts(LastingState::AnotherComputerCut, text);
    }
}
