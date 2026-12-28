#![cfg(test)]

use hanji_configuration::pipe::told::WindowState;

use super::message_of_a_scale::send_a_scale_of_150_percent_to;
use super::stage::Stage;

pub fn tell_a_scale_of_150_percent(stage: &Stage) -> WindowState {
    send_a_scale_of_150_percent_to(stage.hanji.id());
    stage.last_state(|state| state.scale.to_bits() == 1.5_f32.to_bits())
}
