use std::collections::BTreeSet;

use hanji_protocol::trust::{OpenRemoval, OwnKeys};
use hanji_trust::{
    DeviceId, EntryOfARemoval, GroupKind, Member, NewerVersion, Record, SECONDS_OF_A_PLACE,
    Standing, StatementId,
};

use crate::name_field::NameField;
use crate::others::Others;
use crate::others::known_trust::device_of;
use crate::others::panel::{OfTheWindow, Panel, PanelButton, Row};
use crate::others::press::{Chosen, Press};
use crate::others::texts::{self, as_the_topic, spoken_name};

pub(super) const SECONDS_BEFORE_A_PLACE_IS_RENEWED: u64 = 2_592_000;
const SECONDS_IN_A_DAY: u64 = 86_400;
const TITLE_OF_THE_LIST: &str = "컴퓨터 선택";
const THIS_COMPUTER: &str = "이 컴퓨터";
const OWN_DEVICES: &str = "내 기기";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EntryToMark {
    pub entry: EntryOfARemoval,
    pub signed: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RemovalInMind {
    pub kind: GroupKind,
    pub device: DeviceId,
    pub entries: Vec<EntryToMark>,
    pub kept: BTreeSet<StatementId>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Page {
    List,
    SettingUp,
    NamingAnOrganization(NameField),
    Adding,
    TypingACode { field: NameField, is_wrong: bool },
    Joining,
    Device(GroupKind, DeviceId),
    LettingIn(DeviceId),
    Removing(RemovalInMind),
    StillInTheOrganization(DeviceId),
}

pub(super) fn name_of_the_group(record: &Record) -> String {
    match record.kind() {
        GroupKind::Personal => OWN_DEVICES.to_owned(),
        GroupKind::Organization => spoken_name(&record.founding().name),
    }
}

impl Others {
    pub(super) fn show(&mut self, page: Page) {
        if self.page.is_some() {
            self.page = Some(page);
            self.scrolled = 0.0;
        }
    }

    #[must_use]
    pub fn panel(&self, window: OfTheWindow) -> Option<Panel> {
        let mut panel = Panel::default();
        match self.page.as_ref()? {
            Page::List => self.page_of_the_list(&mut panel, window),
            Page::SettingUp => self.page_of_setting_up(&mut panel),
            Page::NamingAnOrganization(field) => {
                panel.title("조직 만들기");
                panel.text("조직의 이름을 입력해 주세요");
                panel.field(field.parts());
                panel.buttons(vec![
                    PanelButton::first("만들기", Press::FoundTheOrganization),
                    PanelButton::other("취소", Press::GoBack),
                ]);
            }
            Page::Adding => self.page_of_adding(&mut panel),
            Page::TypingACode { field, is_wrong } => {
                self.page_of_a_code(&mut panel, (field, *is_wrong));
            }
            Page::Joining => self.page_of_joining(&mut panel),
            Page::Device(kind, device) => self.page_of_a_device(&mut panel, (*kind, *device)),
            Page::LettingIn(device) => self.page_of_letting_in(&mut panel, *device),
            Page::Removing(removal) => self.page_of_a_removal(&mut panel, removal),
            Page::StillInTheOrganization(device) => {
                self.page_of_the_organization_that_is_left(&mut panel, *device);
            }
        }
        Some(panel)
    }

    fn page_of_the_list(&self, panel: &mut Panel, window: OfTheWindow) {
        panel.title_beside(PanelButton::other("닫기", Press::Close), TITLE_OF_THE_LIST);
        let own = self.trust.own();
        panel.row(Row {
            notes: own.iter().map(hanji_trust::Keys::digits).collect(),
            press: Some(Press::Choose(Chosen::ThisComputer)),
            is_selected: window.shown == Chosen::ThisComputer,
            ..Row::of(THIS_COMPUTER.to_owned())
        });
        let mut listed = BTreeSet::new();
        for kind in [GroupKind::Personal, GroupKind::Organization] {
            let Some(record) = self.trust.record_with_a_place((kind, self.seconds())) else {
                continue;
            };
            let members = self.members_to_list(record, &listed);
            if !members.is_empty() {
                panel.section(name_of_the_group(record));
            }
            for member in members {
                listed.insert(member.device);
                panel.row(self.row_of((kind, member), window));
            }
        }
        self.part_of_the_settings(panel);
    }

    fn members_to_list(&self, record: &Record, listed: &BTreeSet<DeviceId>) -> Vec<Member> {
        let own = self.trust.own_device();
        record
            .members_at(self.seconds())
            .into_iter()
            .filter(|member| Some(member.device) != own && !listed.contains(&member.device))
            .collect()
    }

    fn row_of(&self, (kind, member): (GroupKind, Member), window: OfTheWindow) -> Row {
        let device = member.device;
        let is_shown = window.shown == Chosen::Another(device);
        let again = (is_shown && window.is_cut)
            .then(|| PanelButton::first("지금 다시 연결", Press::ConnectAgain));
        let not_joined = self.kept_pairings.waits_for_the_joining_of(device).then(|| {
            "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요"
                .to_owned()
        });
        Row {
            notes: not_joined.into_iter().collect(),
            press: Some(Press::Choose(Chosen::Another(device))),
            is_selected: is_shown,
            buttons: again
                .into_iter()
                .chain([PanelButton::other("관리", Press::Show(kind, device))])
                .collect(),
            ..Row::of(self.name_of(device))
        }
    }

    fn part_of_the_settings(&self, panel: &mut Panel) {
        panel.section("이 컴퓨터의 연결 설정");
        self.part_of_the_named_relay(panel);
        if self.has_no_secure_enclave {
            panel.text(texts::NO_SECURE_ENCLAVE);
        }
        if !self.line.is_reached() || !self.trust.is_told() {
            panel.text(
                "지금 누가 보고 있는지, 다른 기기에서 열기가 켜져 있는지 알 수 없어요. 이 컴퓨터의 터미널과 다시 연결되면 보여 드릴게요",
            );
            return;
        }
        if self.trust.own_keys == Some(OwnKeys::OfAnotherComputer) {
            panel.text(
                "다른 컴퓨터의 연결 설정이 있어요. 이 컴퓨터를 연결하려면 연결 설정을 새로 해 주세요",
            );
            panel.buttons(vec![PanelButton::first(
                "연결 설정 새로 하기",
                Press::StartTheSetUp,
            )]);
            return;
        }
        for (_, text) in self.lasting() {
            if let Some(text) = text {
                panel.text(text);
            }
        }
        self.part_of_who_opens(panel);
        for kind in [GroupKind::Personal, GroupKind::Organization] {
            self.part_of_a_group(panel, kind);
        }
        self.part_of_the_removals(panel);
        panel.buttons(self.buttons_that_begin_a_connection());
        if self.trust.own_device().is_some() {
            panel.buttons_apart(vec![PanelButton::other(
                "연결 설정 새로 하기",
                Press::StartTheSetUp,
            )]);
        }
    }

    fn part_of_who_opens(&self, panel: &mut Panel) {
        if self.trust.own_device().is_some() {
            let (state, button) = if self.trust.is_open == Some(true) {
                (
                    "다른 기기에서 열기가 켜져 있어요",
                    PanelButton::other("끄기", Press::TurnOff),
                )
            } else {
                (
                    "다른 기기에서 열기가 꺼져 있어요",
                    PanelButton::other("켜기", Press::TurnOn),
                )
            };
            panel.row(Row {
                buttons: vec![button],
                ..Row::of(state.to_owned())
            });
        }
        for device in self.trust.attached.iter().flatten() {
            panel.row(Row {
                buttons: vec![PanelButton::other(
                    "연결 끊기",
                    Press::EndTheChannelOf(*device),
                )],
                ..Row::of(format!("{}에서 보고 있어요", self.name_of(*device)))
            });
        }
        let let_in: Vec<&DeviceId> = self.trust.let_in.iter().flatten().collect();
        if !let_in.is_empty() {
            panel.text("이 컴퓨터를 열 수 있는 조직의 기기");
        }
        for device in let_in {
            panel.row(Row {
                buttons: vec![PanelButton::other("목록에서 빼기", Press::TakeOff(*device))],
                ..Row::of(self.name_of(*device))
            });
        }
    }

    fn buttons_that_begin_a_connection(&self) -> Vec<PanelButton> {
        let has_personal = self.trust.record(GroupKind::Personal).is_some();
        let has_organization = self.trust.record(GroupKind::Organization).is_some();
        let own_devices = (!has_personal).then(|| PanelButton {
            is_the_first_choice: !has_organization,
            ..PanelButton::other("내 기기 만들기", Press::FoundThePersonalGroup)
        });
        let organization = (!has_organization)
            .then(|| PanelButton::other("조직 만들기", Press::NameAnOrganization));
        own_devices
            .into_iter()
            .chain(organization)
            .chain([PanelButton::other("코드 입력", Press::TypeACode)])
            .collect()
    }

    fn part_of_a_group(&self, panel: &mut Panel, kind: GroupKind) {
        let (Some(record), Some(own)) = (self.trust.record(kind), self.trust.own_device()) else {
            return;
        };
        self.part_of_the_place((panel, kind), (record, own));
        self.part_of_the_relay(panel, kind);
    }

    fn part_of_the_place(
        &self,
        (panel, kind): (&mut Panel, GroupKind),
        (record, own): (&Record, DeviceId),
    ) {
        match record.standing_at(own, self.seconds()) {
            Standing::PlaceEnded => {
                panel.text(format!(
                    "{}에서 이 컴퓨터의 자리가 끝났어요. 관리자가 연장할 수 있어요",
                    name_of_the_group(record)
                ));
                return;
            }
            Standing::Stranger
            | Standing::Removed
            | Standing::NoLongerApproved
            | Standing::BeyondTheBound => return,
            Standing::Member => {}
        }
        let mut row = Row::of(name_of_the_group(record));
        if record.newer_version() != NewerVersion::NeededToGoOn {
            if self.trust.administers(record) {
                row.buttons
                    .push(PanelButton::other("기기 추가", Press::Add(kind)));
            }
            if kind == GroupKind::Organization {
                self.what_an_organization_adds_to((record, own), &mut row);
            }
        }
        panel.row(row);
    }

    fn what_an_organization_adds_to(&self, (record, own): (&Record, DeviceId), row: &mut Row) {
        let places = self.places_to_renew().len();
        if self.trust.administers(record) && places > 0 {
            row.texts
                .push(format!("30일 안에 자리가 끝나는 기기가 {places}대 있어요"));
            row.buttons.push(PanelButton::other("연장", Press::Renew));
        }
        if record.administrators_at(self.seconds()) == [own] {
            row.texts.push(
                "이 컴퓨터가 하나뿐인 관리자예요. 이 컴퓨터를 잃어버리면 아무도 기기를 추가할 수 없어요. 다른 기기의 관리에서 관리자로 지정해 주세요"
                    .to_owned(),
            );
        }
        row.buttons.push(PanelButton::other(
            "조직에서 나가기",
            Press::StartTheRemoval(GroupKind::Organization, own),
        ));
    }

    pub(super) fn places_to_renew(&self) -> Vec<DeviceId> {
        let now = self.seconds();
        let Some(record) = self.trust.record(GroupKind::Organization) else {
            return Vec::new();
        };
        let mut places = Vec::new();
        for device in record.names().into_keys() {
            let ends_soon = record
                .members_at(now)
                .into_iter()
                .find(|member| member.device == device)
                .and_then(|member| member.place_signed_at)
                .is_some_and(|signed| {
                    signed.saturating_add(SECONDS_OF_A_PLACE)
                        <= now.saturating_add(SECONDS_BEFORE_A_PLACE_IS_RENEWED)
                });
            if ends_soon || record.standing_at(device, now) == Standing::PlaceEnded {
                places.push(device);
            }
        }
        places
    }

    pub(super) fn days_left_of(&self, member: Member) -> Option<u64> {
        let ends = member.place_signed_at?.saturating_add(SECONDS_OF_A_PLACE);
        Some(
            ends.saturating_sub(self.seconds())
                .div_ceil(SECONDS_IN_A_DAY),
        )
    }

    fn part_of_the_removals(&self, panel: &mut Panel) {
        for removal in self.trust.removals.iter().flatten() {
            if !removal.members_that_did_not_tell.is_empty() {
                panel.text(self.text_of_an_open_removal(removal));
            }
        }
        for name in &self.removed_everywhere {
            panel.text(format!("{} 모든 컴퓨터에서 제거됐어요", as_the_topic(name)));
        }
    }

    fn text_of_an_open_removal(&self, removal: &OpenRemoval) -> String {
        let removed = self.name_of(device_of(removal.removed));
        let waited: Vec<String> = removal
            .members_that_did_not_tell
            .iter()
            .map(|member| self.name_of(device_of(*member)))
            .collect();
        format!(
            "{} {removed}의 제거를 아직 알리지 않았어요. {removed}에서 그 컴퓨터를 아직 열 수 있어요. 그 컴퓨터에서 직접 다른 기기에서 열기를 끌 수 있어요",
            as_the_topic(&waited.join(", "))
        )
    }
}
