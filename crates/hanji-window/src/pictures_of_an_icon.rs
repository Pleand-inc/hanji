const BYTES_OF_THE_HEAD_OF_A_PICTURE: u32 = 40;
const BYTES_OF_THE_REST_OF_THE_HEAD: usize = 24;
const BYTES_OF_A_DOT: u32 = 4;
const PLANES: u16 = 1;
const BITS_OF_A_DOT: u16 = 32;
const DOTS_OF_A_STEP_OF_THE_MASK: u16 = 32;
const BYTES_OF_A_STEP_OF_THE_MASK: u32 = 4;
const KIND_OF_AN_ICON: u16 = 1;

pub type Dot = [u8; 4];

pub fn begin_the_list(list: &mut Vec<u8>, pictures: u16) {
    let reserved = 0;
    let head = [reserved, KIND_OF_AN_ICON, pictures];
    list.extend(head.into_iter().flat_map(u16::to_le_bytes));
}

pub fn describe_the_picture(list: &mut Vec<u8>, side: u16) {
    let [side_with_zero_for_256, _] = side.to_le_bytes();
    list.extend([side_with_zero_for_256, side_with_zero_for_256, 0, 0]);
    write_the_planes_and_bits(list);
    list.extend(bytes_of_a_picture(side).to_le_bytes());
}

#[must_use]
pub fn bytes_of_a_picture(side: u16) -> u32 {
    let steps_of_the_mask = u32::from(side.div_ceil(DOTS_OF_A_STEP_OF_THE_MASK));
    let side = u32::from(side);
    let of_the_dots = side * side * BYTES_OF_A_DOT;
    let of_the_mask = side * steps_of_the_mask * BYTES_OF_A_STEP_OF_THE_MASK;
    BYTES_OF_THE_HEAD_OF_A_PICTURE + of_the_dots + of_the_mask
}

pub fn write_the_picture(file: &mut Vec<u8>, picture: &[Dot], side: u16) {
    let rows_from_the_bottom = || picture.chunks(usize::from(side).max(1)).rev();
    file.extend(BYTES_OF_THE_HEAD_OF_A_PICTURE.to_le_bytes());
    file.extend(u32::from(side).to_le_bytes());
    let height_with_the_mask = u32::from(side) * 2;
    file.extend(height_with_the_mask.to_le_bytes());
    write_the_planes_and_bits(file);
    file.extend([0; BYTES_OF_THE_REST_OF_THE_HEAD]);
    file.extend(
        rows_from_the_bottom()
            .flatten()
            .flat_map(|[red, green, blue, cover]| [*blue, *green, *red, *cover]),
    );
    file.extend(
        rows_from_the_bottom()
            .flat_map(|row| row.chunks(usize::from(DOTS_OF_A_STEP_OF_THE_MASK)))
            .flat_map(step_of_the_mask),
    );
}

fn write_the_planes_and_bits(file: &mut Vec<u8>) {
    let planes_and_bits = [PLANES, BITS_OF_A_DOT];
    file.extend(planes_and_bits.into_iter().flat_map(u16::to_le_bytes));
}

fn step_of_the_mask(dots: &[Dot]) -> [u8; 4] {
    let mut bytes = [0; 4];
    for (byte, dots) in bytes.iter_mut().zip(dots.chunks(8)) {
        *byte = dots
            .iter()
            .zip([128, 64, 32, 16, 8, 4, 2, 1])
            .filter(|([.., cover], _)| *cover == 0)
            .fold(0, |bits, (_, bit)| bits | bit);
    }
    bytes
}
