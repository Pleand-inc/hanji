use hanji_channel::{Introduction, Invitation, PairingEnd};
use hanji_trust::GroupKind;

use crate::name_field::NameField;
use crate::others::Others;
use crate::others::adding::{Adding, AddingEnd, ShownAdding};
use crate::others::joining::{Entering, JoiningEnd, ShownJoining};
use crate::others::pages::name_of_the_group;
use crate::others::panel::{Panel, PanelButton, Part};
use crate::others::press::Press;
use crate::others::refused_groups::part_of_a_refused_group;
use crate::others::texts::{self, spoken_name};

pub(super) const fn why_an_adding_ended(end: AddingEnd) -> &'static str {
    match end {
        AddingEnd::RelayDidNotAnswer => {
            "중계 서버가 응답하지 않아서 코드를 만들지 못했어요. 다시 시도해 주세요"
        }
        AddingEnd::NoRoomIsFree | AddingEnd::CodeWasNotDrawn => {
            "코드를 만들지 못했어요. 잠시 뒤에 다시 시도해 주세요"
        }
        AddingEnd::RelayWasLost => {
            "중계 서버와 연결이 끊겨서 추가를 마치지 못했어요. 인터넷 연결을 확인하고 새 코드로 다시 시도해 주세요"
        }
        AddingEnd::Joined => "추가를 마쳤어요",
        AddingEnd::Pairing(end) => match end {
            PairingEnd::CodeDidNotMatch => {
                "입력한 코드가 맞지 않아서 끝냈어요. 새 코드를 만들어 주세요"
            }
            PairingEnd::CodeExpired => "코드가 만료됐어요. 새 코드를 만들어 주세요",
            PairingEnd::KeysNotProven => {
                "추가할 기기를 확인하지 못했어요. 두 기기의 hanji 버전이 같은지 확인하고 새 코드로 다시 시도해 주세요"
            }
            PairingEnd::NameNotAllowed => {
                "추가할 기기의 이름은 1자부터 64자까지 쓸 수 있어요. 그 기기의 이름을 바꿔 주세요"
            }
            PairingEnd::NotApproved | PairingEnd::Cancelled => "추가를 취소했어요",
            PairingEnd::RecordNotValid => {
                "추가할 기기가 그룹 정보를 받지 않았어요. 새 코드로 다시 시도해 주세요"
            }
            PairingEnd::PairingBroken => {
                "추가할 기기와 연결이 끊겼어요. 새 코드로 다시 시도해 주세요"
            }
            PairingEnd::OtherEndLeft => {
                "추가할 기기가 연결을 끊었어요. 새 코드로 다시 시도해 주세요"
            }
        },
    }
}

pub(super) fn why_a_joining_ended(end: JoiningEnd) -> String {
    match end {
        JoiningEnd::NotReached(why) => why.text(""),
        JoiningEnd::KeysWereNotShown => {
            "확인하지 못해서 참여하지 않았어요. 새 코드로 다시 시도해 주세요".to_owned()
        }
        JoiningEnd::Joined => "참여했어요".to_owned(),
        JoiningEnd::Pairing(end) => match end {
            PairingEnd::CodeDidNotMatch => texts::CODE_IS_WRONG,
            PairingEnd::CodeExpired => "코드가 만료됐어요. 새 코드를 만들어 다시 입력해 주세요",
            PairingEnd::KeysNotProven => {
                "이 컴퓨터를 확인하지 못했어요. 두 기기의 hanji 버전이 같은지 확인하고 새 코드로 다시 시도해 주세요"
            }
            PairingEnd::NameNotAllowed => {
                "이 컴퓨터의 이름은 1자부터 64자까지 쓸 수 있어요. 이름을 바꿔 주세요"
            }
            PairingEnd::NotApproved => "다른 기기에서 추가를 취소했어요",
            PairingEnd::Cancelled => "참여를 취소했어요",
            PairingEnd::RecordNotValid => {
                "받은 그룹 정보가 맞지 않아서 참여하지 못했어요. 새 코드로 다시 시도해 주세요"
            }
            PairingEnd::PairingBroken | PairingEnd::OtherEndLeft => texts::NOT_FINISHED,
        }
        .to_owned(),
    }
}

impl Others {
    pub(super) fn page_of_adding(&self, panel: &mut Panel) {
        panel.title("기기 추가");
        let Some(adding) = self.adding_in_the_window() else {
            self.part_of_the_stop(panel);
            return;
        };
        match adding.shown() {
            ShownAdding::WaitsForTheRelay => {
                panel.text("코드를 만들고 있어요");
                panel.buttons(vec![PanelButton::other("취소", Press::DoNotAdd)]);
            }
            ShownAdding::Code {
                digits, is_entered, ..
            } => {
                panel.parts.push(Part::Code(digits));
                panel.text(texts::GIVE_THE_CODE);
                panel.text(texts::holds_until(&self.code_holds_until));
                if is_entered {
                    panel.text(texts::CHECKS_THE_DEVICE);
                }
                panel.buttons(vec![PanelButton::other("취소", Press::DoNotAdd)]);
            }
            ShownAdding::AsksThePerson(introduction) => {
                self.part_of_the_new_device(panel, (adding, &introduction));
            }
            ShownAdding::WaitsForTheJoining(name) => {
                panel.text(texts::waits_for_the_joining_at(&spoken_name(&name)));
                panel.buttons(vec![PanelButton::other("닫기", Press::GoBack)]);
            }
            ShownAdding::IsOver(end) => {
                if self.next_code_at.is_empty() {
                    match self.group_that_the_relay_refuses(adding.kind) {
                        Some(group) if end == AddingEnd::RelayDidNotAnswer => {
                            part_of_a_refused_group(panel, group);
                        }
                        Some(_) | None => panel.text(why_an_adding_ended(end)),
                    }
                    let again = (end != AddingEnd::Joined)
                        .then(|| PanelButton::first("새 코드 만들기", Press::Add(adding.kind)));
                    panel.buttons(
                        again
                            .into_iter()
                            .chain([PanelButton::other("뒤로", Press::GoBack)])
                            .collect(),
                    );
                } else {
                    self.part_of_the_stop(panel);
                }
            }
        }
    }

    fn part_of_the_stop(&self, panel: &mut Panel) {
        panel.text(texts::codes_are_stopped_until(&self.next_code_at));
        panel.buttons(vec![PanelButton::other("뒤로", Press::GoBack)]);
    }

    fn part_of_the_new_device(
        &self,
        panel: &mut Panel,
        (adding, introduction): (&Adding, &Introduction),
    ) {
        let name = spoken_name(&introduction.shown_name);
        panel.section(name.clone());
        panel.parts.push(Part::Code(introduction.digits.clone()));
        panel.text(texts::COMPARE_THE_DIGITS);
        if introduction.is_name_taken {
            panel.text(texts::NAME_IS_TAKEN);
        }
        let mut buttons = vec![PanelButton::first("추가", Press::Approve)];
        match (adding.kind, self.trust.record(adding.kind)) {
            (GroupKind::Organization, Some(record)) => {
                let organization = name_of_the_group(record);
                panel.text(format!(
                    "{organization}에 추가해요. {name}에서는 쓰는 사람이 이 기기를 추가한 컴퓨터만 열 수 있어요"
                ));
                if adding.approves_an_administrator {
                    panel.text("관리자로 추가해요. 관리자는 다른 기기를 추가하고 제거할 수 있어요");
                }
                buttons.push(PanelButton::other(
                    if adding.approves_an_administrator {
                        "관리자 해제"
                    } else {
                        "관리자로 지정"
                    },
                    Press::MarkAsAnAdministrator(!adding.approves_an_administrator),
                ));
            }
            (GroupKind::Personal, _) | (GroupKind::Organization, None) => {
                panel.text(texts::opens_every_own_computer(&name));
            }
        }
        buttons.push(PanelButton::other("취소", Press::DoNotAdd));
        panel.buttons(buttons);
    }

    pub(super) fn page_of_a_code(&self, panel: &mut Panel, (field, is_wrong): (&NameField, bool)) {
        panel.title("코드 입력");
        panel.text("다른 기기에서 기기 추가를 누르면 보이는 코드를 입력해 주세요");
        panel.field(field.parts());
        if is_wrong {
            panel.text(texts::CODE_IS_WRONG);
        }
        if let Some(own) = self.trust.own() {
            panel.text(texts::digits_of_this_computer(&own.digits()));
        }
        panel.buttons(vec![
            PanelButton::first("참여", Press::EnterTheCode),
            PanelButton::other("취소", Press::GoBack),
        ]);
    }

    pub(super) fn page_of_joining(&self, panel: &mut Panel) {
        panel.title("코드 입력");
        if let Some(own) = self.trust.own() {
            panel.text(texts::digits_of_this_computer(&own.digits()));
        }
        match self.entering_in_the_window().map(Entering::shown) {
            Some(ShownJoining::AsksThePerson(invitation)) => {
                part_of_the_invitation(panel, &invitation);
            }
            Some(ShownJoining::IsOver(end)) => {
                panel.text(why_a_joining_ended(end));
                panel.buttons(vec![
                    PanelButton::first("코드 입력", Press::TypeACode),
                    PanelButton::other("뒤로", Press::GoBack),
                ]);
            }
            Some(ShownJoining::IsAtWork) | None => {
                panel.text(texts::WAITS_FOR_THE_APPROVAL);
                panel.buttons(vec![PanelButton::other("취소", Press::DoNotJoin)]);
            }
        }
    }
}

pub(super) fn what_invites(invitation: &Invitation) -> String {
    let record = &invitation.record;
    let approving = record.card_of(invitation.approving);
    let name = approving.map_or_else(String::new, |card| spoken_name(card.name()));
    let digits = approving.map_or_else(String::new, |card| card.keys().digits());
    format!(
        "{name} ({digits})에서 보낸 {}에 참여할까요?",
        name_of_the_group(record)
    )
}

fn part_of_the_invitation(panel: &mut Panel, invitation: &Invitation) {
    panel.text(what_invites(invitation));
    if invitation.record.kind() == GroupKind::Personal {
        panel.text(texts::OPENS_WHILE_IT_IS_ON);
    }
    panel.buttons(vec![
        PanelButton::first("참여", Press::Join),
        PanelButton::other("취소", Press::DoNotJoin),
    ]);
}
