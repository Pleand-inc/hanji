use crate::pictures_of_an_icon::{
    begin_the_list, bytes_of_a_picture, describe_the_picture, write_the_picture,
};

pub use crate::pictures_of_an_icon::Dot;

pub const SIDES: [u8; 2] = [16, 32];
const RED: Dot = [0xC4, 0x2B, 0x1C, 0xFF];
const WHITE: Dot = [0xFF, 0xFF, 0xFF, 0xFF];
const DIGITS: [[u8; 5]; 9] = [
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];
const PLUS: [u8; 3] = [0b010, 0b111, 0b010];

const SIDE_OF_THE_PLACES: u8 = 16;
const DOTS_ACROSS_A_GLYPH: usize = 3;
const SAMPLES_ACROSS_A_DOT: usize = 4;
const COVER_OF_ONE_SAMPLE: u8 = 16;
const PARTS_OF_A_DOT: usize = SAMPLES_ACROSS_A_DOT * 2;
const BYTES_OF_THE_START: u32 = 6;
const BYTES_OF_AN_ENTRY: u32 = 16;
const PICTURES: u16 = 2;

struct Glyph {
    rows: &'static [u8],
    left: usize,
    top: usize,
    side_of_a_dot: usize,
}

#[must_use]
pub fn description_of(count: u32) -> String {
    format!("알림 {count}개")
}

#[must_use]
pub fn picture_of(count: u32, side: u8) -> Vec<Dot> {
    let glyphs = glyphs_of(count, usize::from(side / SIDE_OF_THE_PLACES));
    let side = usize::from(side);
    let places = (0..side).flat_map(|down| (0..side).map(move |across| (across, down)));
    places
        .map(|place| {
            if glyphs.iter().any(|glyph| glyph.covers(place)) {
                WHITE
            } else {
                red_at(place, side)
            }
        })
        .collect()
}

#[must_use]
pub fn icon_file_of(count: u32) -> Vec<u8> {
    let mut file = Vec::new();
    begin_the_list(&mut file, PICTURES);
    let mut place = BYTES_OF_THE_START + BYTES_OF_AN_ENTRY * u32::from(PICTURES);
    for side in SIDES.map(u16::from) {
        describe_the_picture(&mut file, side);
        file.extend(place.to_le_bytes());
        place += bytes_of_a_picture(side);
    }
    for side in SIDES {
        write_the_picture(&mut file, &picture_of(count, side), side.into());
    }
    file
}

fn glyphs_of(count: u32, unit: usize) -> Vec<Glyph> {
    let digit = usize::try_from(count)
        .ok()
        .and_then(|count| count.checked_sub(1))
        .and_then(|before| DIGITS.get(before));
    let Some(digit) = digit else {
        return more_than_nine(unit);
    };
    vec![Glyph {
        rows: digit,
        left: 5 * unit,
        top: 3 * unit,
        side_of_a_dot: 2 * unit,
    }]
}

fn more_than_nine(unit: usize) -> Vec<Glyph> {
    let [.., nine] = &DIGITS;
    vec![
        Glyph {
            rows: nine,
            left: 3 * unit,
            top: 3 * unit,
            side_of_a_dot: 2 * unit,
        },
        Glyph {
            rows: &PLUS,
            left: 10 * unit,
            top: 3 * unit,
            side_of_a_dot: unit,
        },
    ]
}

impl Glyph {
    fn covers(&self, (across, down): (usize, usize)) -> bool {
        let (Some(across), Some(down)) =
            (across.checked_sub(self.left), down.checked_sub(self.top))
        else {
            return false;
        };
        let (Some(column), Some(row)) = (
            across.checked_div(self.side_of_a_dot),
            down.checked_div(self.side_of_a_dot),
        ) else {
            return false;
        };
        let from_the_right = (DOTS_ACROSS_A_GLYPH - 1).checked_sub(column);
        let dots = self.rows.get(row).zip(from_the_right);
        dots.is_some_and(|(dots, from_the_right)| (dots >> from_the_right) & 1 == 1)
    }
}

fn red_at((across, down): (usize, usize), side: usize) -> Dot {
    let middle = side * PARTS_OF_A_DOT / 2;
    let places_in_a_dot = || (0..SAMPLES_ACROSS_A_DOT).map(|sample| 2 * sample + 1);
    let cover = places_in_a_dot()
        .flat_map(|right| places_in_a_dot().map(move |below| (right, below)))
        .filter(|(right, below)| {
            let from_the_middle = [
                across * PARTS_OF_A_DOT + right,
                down * PARTS_OF_A_DOT + below,
            ]
            .map(|place| place.abs_diff(middle).pow(2));
            from_the_middle.into_iter().sum::<usize>() <= middle.pow(2)
        })
        .fold(0_u8, |cover, _| cover.saturating_add(COVER_OF_ONE_SAMPLE));
    if cover == 0 {
        return [0; 4];
    }
    let [red, green, blue, _] = RED;
    [red, green, blue, cover]
}
