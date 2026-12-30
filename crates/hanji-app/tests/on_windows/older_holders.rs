#![cfg(test)]

use std::time::Instant;

use hanji_app::others::Others;
use hanji_app::others::news::News;
use hanji_app::others::press::Press;
use hanji_holder::enclave::Enclave;
use hanji_holder::serving::Reach;
use hanji_protocol::relay::RelayHost;
use hanji_trust::GroupKind;

use crate::room::Room;

const VERSION_WITHOUT_KEYS_ON_WINDOWS: u16 = 5;
const HOLDER_IS_OLDER: &str = "터미널이 앱보다 이전 버전이라서 다른 컴퓨터와 연결할 수 없어요. Windows에서 로그아웃했다가 다시 로그인해 주세요. 열려 있는 탭은 그때 끝나요";

#[test]
fn beside_a_holder_of_before_each_press_for_other_devices_says_to_sign_out() {
    let room = Room::for_the_test("older-holder");
    let reach = Reach::with(Enclave::in_the_folder(room.path()));
    let now = Instant::now();
    let of_this_computer = (room.path(), "this computer".to_owned());
    let mut others = Others::of(of_this_computer, (reach, None), now);
    others.begin_with_the_relay(RelayHost::named_by("relay.example.org"));
    others.the_holder_speaks(VERSION_WITHOUT_KEYS_ON_WINDOWS);

    for press in [
        Press::FoundThePersonalGroup,
        Press::TurnOn,
        Press::Add(GroupKind::Personal),
        Press::TypeACode,
    ] {
        assert_eq!(others.press(press), None);

        let told = News::Happened(HOLDER_IS_OLDER.to_owned());
        assert_eq!(others.advance(now), [told], "{press:?}");
    }
}
