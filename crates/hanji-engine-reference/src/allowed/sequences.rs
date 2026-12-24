use hanji_engine::terminal::MouseReports;

use super::{Given, NOTHING};
use crate::moment::Moment;
use crate::steps::Act;

const COUNTED: [u8; 9] = *b"ILMPSTZae";
const MODES_THAT_REPORT_THE_MOUSE: [u16; 3] = [1000, 1002, 1003];
const MODE_THAT_ONLY_SWITCHES_THE_SCREEN: u16 = 47;
const MODE_THAT_EMPTIES_THE_SCREEN_IT_LEAVES: u16 = 1047;

pub fn count_of_zero(moment: &Moment) -> Option<Given> {
    let (sequence, last) = moment.sequence()?;
    let is_zero =
        !sequence.parameters().is_empty() && moment.number_of_the_plain_sequence(last) == Some(0);
    (is_zero && COUNTED.contains(&last))
        .then(|| Given::instead(format!("\x1B[1{}", char::from(last))))
}

pub fn steps_down_past_the_margin(moment: &Moment) -> Option<Given> {
    let count = moment.number_of_the_plain_sequence(b'e')?.max(1);
    let last_row = moment.before.size.rows.saturating_sub(1);
    let row = moment.before.cursor.row.saturating_add(count).min(last_row);
    (moment.after.cursor.row < row).then(|| Given::instead(format!("\x1B[{count}B")))
}

pub fn one_report_of_the_mouse_after_another(moment: &Moment) -> Option<Given> {
    let (sequence, last) = moment.sequence()?;
    let is_a_switch = sequence.mark() == Some(b'?')
        && sequence.intermediates().is_empty()
        && (last == b'h' || last == b'l');
    let mut in_force = mode_of(moment.before.input_modes.mouse);
    let ends_another = sequence
        .parameters()
        .iter()
        .map(|mode| mode.value)
        .filter(|mode| MODES_THAT_REPORT_THE_MOUSE.contains(mode))
        .any(|mode| {
            let before_it = in_force;
            in_force = (last == b'h').then_some(mode);
            before_it.is_some_and(|before_it| before_it != mode)
        });
    (is_a_switch && ends_another).then(|| {
        let ended = MODES_THAT_REPORT_THE_MOUSE.map(|mode| format!("\x1B[?{mode}l"));
        let set = mode_of(moment.after.input_modes.mouse)
            .map_or_else(String::new, |mode| format!("\x1B[?{mode}h"));
        Given::after([ended.concat(), set].concat())
    })
}

pub fn switch_back_at_a_pending_wrap(moment: &Moment) -> Option<Given> {
    let (sequence, _) = moment.sequence()?;
    let modes = sequence.parameters().iter().map(|mode| mode.value);
    let keeps_the_wrap = moment.leaves_the_alternate_screen()
        && moment.after.is_a_wrap_pending
        && modes
            .clone()
            .any(|mode| mode == MODE_THAT_EMPTIES_THE_SCREEN_IT_LEAVES);
    keeps_the_wrap.then(|| {
        let modes: Vec<String> = modes
            .map(|mode| {
                if mode == MODE_THAT_EMPTIES_THE_SCREEN_IT_LEAVES {
                    MODE_THAT_ONLY_SWITCHES_THE_SCREEN
                } else {
                    mode
                }
            })
            .map(|mode| mode.to_string())
            .collect();
        Given::instead(format!("\x1B[?{}l", modes.join(";")))
    })
}

pub fn step_up_at_a_pending_wrap(moment: &Moment) -> Option<Given> {
    let before = moment.before;
    let [Act::Escape(sequence, b'M')] = moment.step()?.acts.as_slice() else {
        return None;
    };
    let leads_nowhere = before.cursor.row == 0 && before.margins.first > 0;
    (sequence.intermediates().is_empty() && before.is_a_wrap_pending && leads_nowhere)
        .then(|| Given::instead(NOTHING))
}

fn mode_of(reports: MouseReports) -> Option<u16> {
    match reports {
        MouseReports::None => None,
        MouseReports::Presses => Some(1000),
        MouseReports::PressesAndDrags => Some(1002),
        MouseReports::AllMotion => Some(1003),
    }
}
