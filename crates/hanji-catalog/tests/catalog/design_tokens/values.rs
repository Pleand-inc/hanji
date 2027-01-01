#![cfg(test)]

use hanji_catalog::tokens::written::{TableName, WrittenTokens, WrittenValue};
use hanji_configuration::pipe::shape::Color;

use crate::world::shipped;

const COLORS: [(&str, u32, u32); 21] = [
    ("color-text-primary", 0x1d_1d1f, 0xe6_e6e8),
    ("color-text-quiet", 0x55_555c, 0xad_adb5),
    ("color-text-waiting", 0x8a_4300, 0xf0_a35c),
    ("color-text-error", 0xa8_221b, 0xff_8a80),
    ("color-text-done", 0x1b_642a, 0x7f_d08a),
    ("color-text-on-accent", 0xff_ffff, 0xff_ffff),
    ("color-background-panel", 0xf3_f3f5, 0x23_2326),
    ("color-background-raised", 0xf6_f6f8, 0x22_2226),
    ("color-background-shown", 0xcf_cfd8, 0x3f_3f46),
    ("color-background-hover", 0xde_dee4, 0x34_343a),
    ("color-background-accent", 0x2f_6bdb, 0x33_69cf),
    ("color-background-accent-hover", 0x22_58c4, 0x2b_59b0),
    ("color-background-accent-pressed", 0x1a_47a1, 0x22_4a95),
    ("color-background-page", 0xff_ffff, 0x18_181a),
    ("color-background-track", 0xe6_e6ea, 0x2e_2e34),
    ("color-background-thumb", 0xff_ffff, 0x4b_4b54),
    ("color-background-off", 0x8a_8a94, 0x7c_7c86),
    ("color-background-off-hover", 0x74_747e, 0x8c_8c96),
    ("color-background-knob", 0xff_ffff, 0xff_ffff),
    ("color-border-edge", 0xcf_cfd6, 0x3f_3f46),
    ("color-border-accent", 0x2f_6bdb, 0x6f_9cf3),
];
const SIZES: [(&str, WrittenValue); 45] = [
    ("text-title", WrittenValue::Number(24.0)),
    ("text-sign", WrittenValue::Number(16.0)),
    ("text-body", WrittenValue::Number(14.0)),
    ("text-name", WrittenValue::Number(13.0)),
    ("text-small", WrittenValue::Number(12.0)),
    ("size-list", WrittenValue::Number(240.0)),
    ("size-start", WrittenValue::Number(440.0)),
    ("size-page", WrittenValue::Number(600.0)),
    ("size-row", WrittenValue::Number(46.0)),
    ("size-folder", WrittenValue::Number(56.0)),
    ("size-setting", WrittenValue::Number(52.0)),
    ("size-sample", WrittenValue::Number(104.0)),
    ("size-line", WrittenValue::Number(32.0)),
    ("size-main-button", WrittenValue::Number(40.0)),
    ("size-mark", WrittenValue::Number(14.0)),
    ("size-control", WrittenValue::Number(28.0)),
    ("size-button", WrittenValue::Number(56.0)),
    ("size-choice", WrittenValue::Number(44.0)),
    ("size-wide-choice", WrittenValue::Number(64.0)),
    ("size-number", WrittenValue::Number(32.0)),
    ("size-switch", WrittenValue::Number(40.0)),
    ("size-knob", WrittenValue::Number(20.0)),
    ("size-command-palette", WrittenValue::Number(560.0)),
    ("size-command-field", WrittenValue::Number(48.0)),
    ("size-command", WrittenValue::Number(36.0)),
    ("size-drawer", WrittenValue::Percent(40.0)),
    ("spacing-page", WrittenValue::Number(24.0)),
    ("spacing-folder", WrittenValue::Number(16.0)),
    ("spacing-list", WrittenValue::Number(8.0)),
    ("spacing-rows", WrittenValue::Number(2.0)),
    ("spacing-groups", WrittenValue::Number(24.0)),
    ("spacing-title", WrittenValue::Number(8.0)),
    ("spacing-setting", WrittenValue::Number(12.0)),
    ("spacing-sample", WrittenValue::Number(16.0)),
    ("spacing-row", WrittenValue::Number(6.0)),
    ("spacing-in-row", WrittenValue::Number(8.0)),
    ("spacing-lines", WrittenValue::Number(2.0)),
    ("spacing-control", WrittenValue::Number(4.0)),
    ("spacing-track", WrittenValue::Number(2.0)),
    ("spacing-bar", WrittenValue::Number(4.0)),
    ("radius-control", WrittenValue::Number(6.0)),
    ("radius-choice", WrittenValue::Number(4.0)),
    ("radius-switch", WrittenValue::Number(12.0)),
    ("radius-knob", WrittenValue::Number(10.0)),
    ("radius-group", WrittenValue::Number(10.0)),
];

fn color((name, written): (&str, u32)) -> (String, WrittenValue) {
    let [_, red, green, blue] = written.to_be_bytes();
    let color = Color {
        red,
        green,
        blue,
        alpha: u8::MAX,
    };
    (name.to_owned(), WrittenValue::Color(color))
}

fn wanted_in(table: TableName) -> Vec<(String, WrittenValue)> {
    match table {
        TableName::LightColors => COLORS.map(|(name, light, _)| color((name, light))).into(),
        TableName::DarkColors => COLORS.map(|(name, _, dark)| color((name, dark))).into(),
        TableName::Sizes => SIZES.map(|(name, value)| (name.to_owned(), value)).into(),
    }
}

#[test]
fn the_three_tables_hold_these_values_and_nothing_else() {
    let written = WrittenTokens::of(&shipped()).unwrap();

    for table in TableName::ALL {
        let held = written.all.iter().filter(|token| token.table == table);
        let held: Vec<(String, WrittenValue)> = held
            .map(|token| (token.name.clone(), token.value.unwrap()))
            .collect();

        assert_eq!(held, wanted_in(table), "{table:?}");
    }
}
