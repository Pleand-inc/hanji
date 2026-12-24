#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Dropped,
    ControlByte,
    Bell,
    Cancel,
    Escape,
    Intermediate,
    Parameter,
    Mark,
    OpensControl,
    OpensOsc,
    OpensDcs,
    OpensIgnored,
    Backslash,
    Final,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Text,
    Escape,
    EscapeIntermediate,
    ControlSequence,
    ControlParameters,
    ControlIntermediate,
    ControlIgnored,
    Osc,
    OscEscape,
    Dcs,
    DcsEscape,
    IgnoredString,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Nothing,
    Print,
    Execute,
    BeginEscape,
    BeginControl,
    BeginString,
    Collect,
    Parameter,
    Mark,
    DispatchEscape,
    DispatchControl,
    Put,
    EndOsc,
    EndDcs,
}

#[must_use]
pub fn class_of(byte: u8) -> Class {
    match byte {
        0x00 | 0x7F => Class::Dropped,
        0x01..=0x06 | 0x08..=0x17 | 0x19 | 0x1C..=0x1F => Class::ControlByte,
        0x07 => Class::Bell,
        0x18 | 0x1A => Class::Cancel,
        0x1B => Class::Escape,
        0x20..=0x2F => Class::Intermediate,
        0x30..=0x3B => Class::Parameter,
        0x3C..=0x3F => Class::Mark,
        0x40..=0x4F | 0x51..=0x57 | 0x59 | 0x5A | 0x60..=0x7E => Class::Final,
        0x50 => Class::OpensDcs,
        0x58 | 0x5E | 0x5F => Class::OpensIgnored,
        0x5B => Class::OpensControl,
        0x5C => Class::Backslash,
        0x5D => Class::OpensOsc,
        0x80..=0xFF => Class::High,
    }
}

#[must_use]
pub fn next_state(state: State, class: Class) -> State {
    match state {
        State::Text => after_text(class),
        State::Escape => after_escape(class, State::Escape),
        State::OscEscape => after_escape(class, State::OscEscape),
        State::DcsEscape => after_escape(class, State::DcsEscape),
        State::EscapeIntermediate => after_an_intermediate_of_an_escape(class),
        State::ControlSequence => after_the_opening_of_a_control_sequence(class),
        State::ControlParameters => after_a_parameter(class),
        State::ControlIntermediate => after_an_intermediate_of_a_control_sequence(class),
        State::ControlIgnored => inside_an_ignored_control_sequence(class),
        State::Osc => inside_an_osc(class),
        State::Dcs => inside_a_dcs(class),
        State::IgnoredString => inside_an_ignored_string(class),
    }
}

fn after_text(class: Class) -> State {
    match class {
        Class::Escape => State::Escape,
        Class::Dropped
        | Class::ControlByte
        | Class::Bell
        | Class::Cancel
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn after_escape(class: Class, when_the_byte_is_dropped: State) -> State {
    match class {
        Class::Dropped => when_the_byte_is_dropped,
        Class::ControlByte | Class::Bell | Class::Escape => State::Escape,
        Class::Intermediate => State::EscapeIntermediate,
        Class::OpensControl => State::ControlSequence,
        Class::OpensOsc => State::Osc,
        Class::OpensDcs => State::Dcs,
        Class::OpensIgnored => State::IgnoredString,
        Class::Cancel
        | Class::Parameter
        | Class::Mark
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn after_an_intermediate_of_an_escape(class: Class) -> State {
    match class {
        Class::Dropped | Class::ControlByte | Class::Bell | Class::Intermediate => {
            State::EscapeIntermediate
        }
        Class::Escape => State::Escape,
        Class::Cancel
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn after_the_opening_of_a_control_sequence(class: Class) -> State {
    match class {
        Class::Dropped | Class::ControlByte | Class::Bell => State::ControlSequence,
        Class::Parameter | Class::Mark => State::ControlParameters,
        Class::Intermediate => State::ControlIntermediate,
        Class::Escape => State::Escape,
        Class::Cancel
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn after_a_parameter(class: Class) -> State {
    match class {
        Class::Dropped | Class::ControlByte | Class::Bell | Class::Parameter => {
            State::ControlParameters
        }
        Class::Mark => State::ControlIgnored,
        Class::Intermediate => State::ControlIntermediate,
        Class::Escape => State::Escape,
        Class::Cancel
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn after_an_intermediate_of_a_control_sequence(class: Class) -> State {
    match class {
        Class::Dropped | Class::ControlByte | Class::Bell | Class::Intermediate => {
            State::ControlIntermediate
        }
        Class::Parameter | Class::Mark => State::ControlIgnored,
        Class::Escape => State::Escape,
        Class::Cancel
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn inside_an_ignored_control_sequence(class: Class) -> State {
    match class {
        Class::Dropped
        | Class::ControlByte
        | Class::Bell
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark => State::ControlIgnored,
        Class::Escape => State::Escape,
        Class::Cancel
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Text,
    }
}

fn inside_an_osc(class: Class) -> State {
    match class {
        Class::Escape => State::OscEscape,
        Class::Bell | Class::Cancel => State::Text,
        Class::Dropped
        | Class::ControlByte
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Osc,
    }
}

fn inside_a_dcs(class: Class) -> State {
    match class {
        Class::Escape => State::DcsEscape,
        Class::Cancel => State::Text,
        Class::Dropped
        | Class::ControlByte
        | Class::Bell
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::Dcs,
    }
}

fn inside_an_ignored_string(class: Class) -> State {
    match class {
        Class::Escape => State::Escape,
        Class::Cancel => State::Text,
        Class::Dropped
        | Class::ControlByte
        | Class::Bell
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => State::IgnoredString,
    }
}

#[must_use]
pub fn action_of(state: State, class: Class) -> Action {
    match state {
        State::Text => in_text(class),
        State::Escape => at_an_escape(class, Action::Nothing),
        State::OscEscape => at_an_escape(class, Action::EndOsc),
        State::DcsEscape => at_an_escape(class, Action::EndDcs),
        State::EscapeIntermediate => at_an_intermediate_of_an_escape(class),
        State::ControlSequence => at_the_opening_of_a_control_sequence(class),
        State::ControlParameters => at_a_parameter(class),
        State::ControlIntermediate => at_an_intermediate_of_a_control_sequence(class),
        State::ControlIgnored => in_an_ignored_control_sequence(class),
        State::Osc => in_an_osc(class),
        State::Dcs => in_a_dcs(class),
        State::IgnoredString => in_an_ignored_string(class),
    }
}

fn in_text(class: Class) -> Action {
    match class {
        Class::Dropped | Class::Cancel => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => Action::Print,
    }
}

fn at_an_escape(class: Class, at_a_backslash: Action) -> Action {
    match class {
        Class::Dropped | Class::Cancel | Class::OpensIgnored => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate => Action::Collect,
        Class::Parameter | Class::Mark | Class::Final => Action::DispatchEscape,
        Class::OpensControl => Action::BeginControl,
        Class::OpensOsc | Class::OpensDcs => Action::BeginString,
        Class::Backslash => at_a_backslash,
        Class::High => Action::Print,
    }
}

fn at_an_intermediate_of_an_escape(class: Class) -> Action {
    match class {
        Class::Dropped | Class::Cancel => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate => Action::Collect,
        Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final => Action::DispatchEscape,
        Class::High => Action::Print,
    }
}

fn at_the_opening_of_a_control_sequence(class: Class) -> Action {
    match class {
        Class::Dropped | Class::Cancel => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate => Action::Collect,
        Class::Parameter => Action::Parameter,
        Class::Mark => Action::Mark,
        Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final => Action::DispatchControl,
        Class::High => Action::Print,
    }
}

fn at_a_parameter(class: Class) -> Action {
    match class {
        Class::Dropped | Class::Cancel | Class::Mark => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate => Action::Collect,
        Class::Parameter => Action::Parameter,
        Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final => Action::DispatchControl,
        Class::High => Action::Print,
    }
}

fn at_an_intermediate_of_a_control_sequence(class: Class) -> Action {
    match class {
        Class::Dropped | Class::Cancel | Class::Parameter | Class::Mark => Action::Nothing,
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::Intermediate => Action::Collect,
        Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final => Action::DispatchControl,
        Class::High => Action::Print,
    }
}

fn in_an_ignored_control_sequence(class: Class) -> Action {
    match class {
        Class::ControlByte | Class::Bell => Action::Execute,
        Class::Escape => Action::BeginEscape,
        Class::High => Action::Print,
        Class::Dropped
        | Class::Cancel
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final => Action::Nothing,
    }
}

fn in_an_osc(class: Class) -> Action {
    match class {
        Class::Bell => Action::EndOsc,
        Class::Escape => Action::BeginEscape,
        Class::Dropped | Class::ControlByte | Class::Cancel => Action::Nothing,
        Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => Action::Put,
    }
}

fn in_a_dcs(class: Class) -> Action {
    match class {
        Class::Escape => Action::BeginEscape,
        Class::Dropped | Class::ControlByte | Class::Bell | Class::Cancel => Action::Nothing,
        Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => Action::Put,
    }
}

fn in_an_ignored_string(class: Class) -> Action {
    match class {
        Class::Escape => Action::BeginEscape,
        Class::Dropped
        | Class::ControlByte
        | Class::Bell
        | Class::Cancel
        | Class::Intermediate
        | Class::Parameter
        | Class::Mark
        | Class::OpensControl
        | Class::OpensOsc
        | Class::OpensDcs
        | Class::OpensIgnored
        | Class::Backslash
        | Class::Final
        | Class::High => Action::Nothing,
    }
}
