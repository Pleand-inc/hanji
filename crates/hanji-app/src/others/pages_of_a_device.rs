use hanji_trust::{DeviceId, EntryOfARemoval, GroupKind, Trusted};

use crate::others::Others;
use crate::others::pages::{EntryToMark, RemovalInMind, name_of_the_group};
use crate::others::panel::{Panel, PanelButton, Row};
use crate::others::press::Press;
use crate::others::texts::{self, LET_IT_OPEN, as_the_object, as_the_topic};

impl Others {
    fn part_of_the_name(&self, panel: &mut Panel, device: DeviceId) {
        panel.title(self.name_of(device));
        panel.quiet_text(self.digits_of(device));
    }

    pub(super) fn page_of_a_device(
        &self,
        panel: &mut Panel,
        (kind, device): (GroupKind, DeviceId),
    ) {
        self.part_of_the_name(panel, device);
        let now = self.seconds();
        let organization = self
            .trust
            .record_with_a_place((GroupKind::Organization, now));
        let place = organization.and_then(|record| {
            record
                .members_at(now)
                .into_iter()
                .find(|member| member.device == device)
        });
        if self.kept_pairings.waits_for_the_joining_of(device) {
            panel.text(
                "추가했지만 아직 참여하지 않았어요. 새 코드를 만들어 그 기기에서 입력하면 마칠 수 있어요",
            );
        }
        let mut buttons = Vec::new();
        if let (Some(place), Some(record)) = (place, organization) {
            if place.administrator {
                panel.text(format!("{}의 관리자예요", name_of_the_group(record)));
            } else if let Some(days) = self.days_left_of(place) {
                panel.text(format!(
                    "{}의 자리가 {days}일 뒤에 끝나요",
                    name_of_the_group(record)
                ));
            }
            let is_let_in = self.trust.let_in.iter().flatten().any(|one| *one == device);
            buttons.push(if is_let_in {
                PanelButton::other("목록에서 빼기", Press::TakeOff(device))
            } else {
                PanelButton::other(LET_IT_OPEN, Press::AskWhetherToLetIn(device))
            });
            if self.trust.administers(record) && !place.administrator {
                buttons.push(PanelButton::other(
                    "관리자로 지정",
                    Press::MakeAnAdministrator(device),
                ));
            }
        }
        for of in [GroupKind::Personal, GroupKind::Organization] {
            let may_remove = self
                .trust
                .record_with_a_place((of, now))
                .is_some_and(|record| record.admits(device, now) && self.trust.administers(record));
            if may_remove && (of == kind || of == GroupKind::Organization) {
                buttons.push(PanelButton::other(
                    match of {
                        GroupKind::Personal => "내 기기에서 제거",
                        GroupKind::Organization => "조직에서 제거",
                    },
                    Press::StartTheRemoval(of, device),
                ));
            }
        }
        buttons.push(PanelButton::other("뒤로", Press::GoBack));
        panel.buttons(buttons);
    }

    pub(super) fn page_of_letting_in(&self, panel: &mut Panel, device: DeviceId) {
        self.part_of_the_name(panel, device);
        panel.text(format!(
            "{}에서 이 컴퓨터의 모든 탭을 보고 명령을 실행할 수 있어요",
            self.name_of(device)
        ));
        panel.text("그 기기에 같은 숫자가 보일 때만 이 컴퓨터를 열게 해 주세요");
        panel.buttons(vec![
            PanelButton::first(LET_IT_OPEN, Press::LetIn(device)),
            PanelButton::other("취소", Press::GoBack),
        ]);
    }

    fn text_of_an_entry(&self, entry: &EntryOfARemoval) -> String {
        match &entry.trusted {
            Trusted::LetIn {
                device,
                as_administrator: false,
            } => format!("{} 추가", self.name_of(*device)),
            Trusted::LetIn {
                device,
                as_administrator: true,
            } => format!("{} 관리자로 추가", self.name_of(*device)),
            Trusted::Renewed(devices) => {
                let names: Vec<String> =
                    devices.iter().map(|device| self.name_of(*device)).collect();
                format!("{} 연장", names.join(", "))
            }
            Trusted::MadeAdministrator(device) => {
                format!("{} 관리자로 지정", self.name_of(*device))
            }
        }
    }

    fn row_of_an_entry(&self, (one, is_kept): (&EntryToMark, bool)) -> Row {
        let goes_with_it: Vec<String> = one
            .entry
            .goes_with_it
            .iter()
            .map(|device| self.name_of(*device))
            .collect();
        let mark = if is_kept {
            "남겨요"
        } else {
            "함께 제거해요"
        };
        let mut notes = vec![format!("{}. {mark}", one.signed)];
        if !goes_with_it.is_empty() {
            notes.push(format!(
                "이 기기가 추가한 기기: {}",
                goes_with_it.join(", ")
            ));
        }
        Row {
            notes,
            is_selected: is_kept,
            buttons: vec![PanelButton::other(
                if is_kept {
                    "함께 제거"
                } else {
                    "남기기"
                },
                Press::Keep(one.entry.statement, !is_kept),
            )],
            ..Row::of(self.text_of_an_entry(&one.entry))
        }
    }

    pub(super) fn page_of_a_removal(&self, panel: &mut Panel, removal: &RemovalInMind) {
        let device = removal.device;
        self.part_of_the_name(panel, device);
        let own = self.trust.own_device();
        let is_the_only_administrator = removal.kind == GroupKind::Organization
            && own == Some(device)
            && self
                .trust
                .record(removal.kind)
                .is_some_and(|record| record.administrators_at(self.seconds()) == [device]);
        panel.text(format!(
            "{} {}에서 제거해요. 제거하면 되돌릴 수 없고, 다시 추가하려면 그 기기에서 연결 설정을 새로 해야 해요",
            as_the_object(&self.name_of(device)),
            match (removal.kind, self.trust.record(removal.kind)) {
                (GroupKind::Organization, Some(record)) => name_of_the_group(record),
                (GroupKind::Personal, _) | (GroupKind::Organization, None) => "내 기기".to_owned(),
            }
        ));
        if is_the_only_administrator {
            panel.text(
                "이 컴퓨터가 하나뿐인 관리자예요. 나가면 아무도 기기를 추가하거나 연장할 수 없고, 모든 자리가 90일 안에 끝나요. 나가기 전에 다른 기기를 관리자로 지정해 주세요",
            );
            for member in self
                .trust
                .record(removal.kind)
                .map_or_default(|record| record.members_at(self.seconds()))
            {
                if member.device != device {
                    panel.row(Row {
                        buttons: vec![PanelButton::other(
                            "관리자로 지정",
                            Press::MakeAnAdministrator(member.device),
                        )],
                        ..Row::of(self.name_of(member.device))
                    });
                }
            }
        }
        if !removal.entries.is_empty() {
            panel.text("이 기기가 추가하거나 바꾼 것이에요. 남길 것을 골라 주세요");
        }
        for one in &removal.entries {
            let is_kept = removal.kept.contains(&one.entry.statement);
            panel.row(self.row_of_an_entry((one, is_kept)));
        }
        panel.buttons(vec![
            PanelButton::first("제거", Press::Remove),
            PanelButton::other("취소", Press::GoBack),
        ]);
    }

    pub(super) fn page_of_the_organization_that_is_left(
        &self,
        panel: &mut Panel,
        device: DeviceId,
    ) {
        self.part_of_the_name(panel, device);
        let Some(record) = self.trust.record(GroupKind::Organization) else {
            return;
        };
        let organization = name_of_the_group(record);
        panel.text(format!(
            "{} 아직 {organization}의 기기라서, 거기에서 이 기기를 추가한 컴퓨터를 열 수 있어요. {organization}의 관리자가 제거해야 해요",
            as_the_topic(&self.name_of(device))
        ));
        let mut buttons = Vec::new();
        if self.trust.administers(record) {
            buttons.push(PanelButton::first(
                "조직에서 제거",
                Press::StartTheRemoval(GroupKind::Organization, device),
            ));
        }
        buttons.push(PanelButton::other("뒤로", Press::GoBack));
        panel.buttons(buttons);
    }

    pub(super) fn page_of_setting_up(&self, panel: &mut Panel) {
        panel.title("연결 설정 새로 하기");
        let groups: Vec<String> = [GroupKind::Personal, GroupKind::Organization]
            .into_iter()
            .filter_map(|kind| self.trust.record(kind))
            .map(name_of_the_group)
            .collect();
        if groups.is_empty() {
            panel.text("이 컴퓨터의 연결 설정을 새로 만들어요");
        } else {
            panel.text(format!(
                "이 컴퓨터가 {}에서 자리를 잃어요. 되돌릴 수 없고, 다시 참여하려면 새 코드가 필요해요",
                groups.join(", ")
            ));
            panel.text("열 수 있는 기기 목록은 비워지고 다른 기기에서 열기는 꺼져요");
        }
        if self.has_no_secure_enclave {
            panel.text(texts::NO_SECURE_ENCLAVE);
        }
        panel.buttons(vec![
            PanelButton::first("새로 하기", Press::SetUpAnew),
            PanelButton::other("취소", Press::GoBack),
        ]);
    }
}
