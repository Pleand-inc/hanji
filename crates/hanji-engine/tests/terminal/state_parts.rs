#![cfg(test)]

use hanji_engine::terminal::{Failure, Terminal};

pub type Change = (&'static str, Vec<u8>);

pub const FORM: [u8; 4] = [1, 0, 0, 0];

pub const PARAMETERS: u8 = 4;
pub const OSC: u8 = 7;
pub const DCS: u8 = 9;
pub const IDLE: [u8; 4] = [0; 4];
pub const NO_TITLE_AND_NO_MESSAGE: [u8; 2] = [0; 2];
pub const WITH_THE_APP_FROM_ABOVE: u8 = 1;
pub const WITH_AN_APP_OF_ITS_OWN: u8 = 0;
pub const LETTER: [u8; 6] = [b'a', 0, 0, 1, 0, 0];

const STOPS_AT_EACH_8TH_COLUMN: [u8; 125] = {
    let mut stops = [1; 125];
    stops[0] = 0;
    stops
};

const ONE_LETTER: [(&str, &[u8]); 57] = [
    ("form", &FORM),
    ("size", &[2, 0, 1, 0]),
    ("looks", &[0; 8]),
    ("links", &[0; 12]),
    ("history: numbering", &[0; 8]),
    ("history: number after the last row", &[0; 8]),
    ("history: goes on", &[0]),
    ("history: blocks", &[0; 5]),
    ("history: bytes before", &[0; 4]),
    ("history: places of lines", &[0; 4]),
    ("history: lines", &[0; 4]),
    ("main: prompt", &[0]),
    ("main: change", &[1, 0, 0, 0, 0, 0, 0, 0]),
    ("main: end of the row", &[0, 0]),
    ("main: cells", &[1, 0, b'a', 0, 0, 1, 0, 0]),
    ("main: links", &[0]),
    ("main: further rows", &[]),
    ("main: held", &[0]),
    ("main: saved", &[0]),
    ("main: keyboard", &[0; 4]),
    ("alternate: prompt", &[0]),
    ("alternate: change", &[0; 8]),
    ("alternate: row", &[0; 5]),
    ("alternate: further rows", &[]),
    ("alternate: held", &[0]),
    ("alternate: saved", &[0]),
    ("alternate: keyboard", &[0; 4]),
    ("in use", &[0]),
    ("cursor", &[0, 0, 1, 0, 0, 0]),
    ("cursor left on the main screen", &[0; 6]),
    ("pen", &[0; 14]),
    ("sets", &[0; 3]),
    ("modes", &[1, 0, 0]),
    ("margins", &[0, 0, 1, 0]),
    ("tab stops", &STOPS_AT_EACH_8TH_COLUMN),
    ("last character", &[1, 1, 0, 0, 0, b'a', 0, 0, 0, 1, 0]),
    ("joining", &[0]),
    ("open link", &[0]),
    ("reader: state", &[0]),
    ("reader: character", &[0; 5]),
    ("reader: parameters", &[0; 5]),
    ("reader: intermediates", &[0; 6]),
    ("reader: open string", &[0]),
    ("input modes", &[0, 0, 0, 0, 1, 0, 0, 0]),
    ("look of the cursor", &[1, 0, 0]),
    ("last change", &[1, 0, 0, 0, 0, 0, 0, 0]),
    ("picture", &[0]),
    ("entry of the alternate screen", &[0; 2]),
    ("command", &[0]),
    ("colors of the viewer", &[0; 2]),
    ("replies", &[0; 4]),
    ("title", &[0; 4]),
    ("directory", &[0]),
    ("copied text", &[0]),
    ("bell", &[0]),
    ("statuses", &[0; 12]),
    ("lacked memory", &[0]),
];

pub fn state_with(changed: &[Change]) -> Vec<u8> {
    for (name, _) in changed {
        assert!(ONE_LETTER.iter().any(|(part, _)| part == name), "{name}");
    }
    ONE_LETTER
        .iter()
        .flat_map(|(part, usual)| {
            changed
                .iter()
                .find(|(name, _)| part == name)
                .map_or(*usual, |(_, bytes)| bytes)
        })
        .copied()
        .collect()
}

pub fn state_of_one_letter() -> Vec<u8> {
    state_with(&[])
}

pub fn as_4_bytes(number: usize) -> [u8; 4] {
    u32::try_from(number).unwrap().to_le_bytes()
}

pub fn as_8_bytes(number: usize) -> [u8; 8] {
    u64::try_from(number).unwrap().to_le_bytes()
}

pub fn with_its_length(bytes: &[u8]) -> Vec<u8> {
    [&as_4_bytes(bytes.len()), bytes].concat()
}

pub fn part(name: &'static str, bytes: &[u8]) -> Change {
    (name, bytes.to_vec())
}

pub fn as_2_bytes(number: usize) -> [u8; 2] {
    u16::try_from(number).unwrap().to_le_bytes()
}

pub fn letters(count: usize) -> Vec<u8> {
    vec![b'a'; count]
}

pub fn when_it_is_there(bytes: &[u8]) -> Vec<u8> {
    [&[1], bytes].concat()
}

pub fn size_of_the_state(columns: usize, rows: usize) -> Change {
    part("size", &[as_2_bytes(columns), as_2_bytes(rows)].concat())
}

pub fn rows(count: usize) -> Vec<Change> {
    let further_rows = vec![0; 13 * (count - 1)];
    vec![
        size_of_the_state(2, count),
        part("main: further rows", &further_rows),
        part("alternate: further rows", &further_rows),
        part("margins", &[[0; 2], as_2_bytes(count)].concat()),
    ]
}

pub fn cells(cells: &[[u8; 6]]) -> Change {
    let bytes = [as_2_bytes(cells.len()).as_slice(), &cells.concat()].concat();
    part("main: cells", &bytes)
}

pub fn table_of_looks(places: usize, looks: &[Vec<u8>]) -> Change {
    let counts = [as_4_bytes(places), as_4_bytes(looks.len())].concat();
    part("looks", &[counts, looks.concat()].concat())
}

pub fn table_of_links(links: &[(&[u8], &[u8])]) -> Change {
    let links_as_bytes = links
        .iter()
        .flat_map(|(id, address)| [with_its_length(id), with_its_length(address)].concat());
    let mut bytes = [&[0; 8], as_4_bytes(links.len()).as_slice()].concat();
    bytes.extend(links_as_bytes);
    part("links", &bytes)
}

pub fn line(cells: usize, text: &[u8]) -> Vec<u8> {
    [&as_2_bytes(cells), [0].as_slice(), &with_its_length(text)].concat()
}

pub fn blocks(count: usize) -> Change {
    let bytes = [[1].as_slice(), &as_4_bytes(count)].concat();
    part("history: blocks", &bytes)
}

pub fn places_of_lines(count: usize) -> Change {
    part("history: places of lines", &as_4_bytes(count))
}

pub fn lines(lines: &[Vec<u8>]) -> Change {
    let bytes = [as_4_bytes(lines.len()).as_slice(), &lines.concat()].concat();
    part("history: lines", &bytes)
}

pub fn rows_of_the_history(count: usize) -> Change {
    part("history: number after the last row", &as_8_bytes(count))
}

pub fn history_of_one_line(line: Vec<u8>) -> Vec<Change> {
    vec![
        blocks(1),
        places_of_lines(1),
        lines(&[line]),
        rows_of_the_history(10_000),
    ]
}

pub fn last_character(points: &[char], cells: u8) -> Change {
    let mut bytes = when_it_is_there(&as_4_bytes(points.len()));
    for point in points {
        bytes.extend(u32::from(*point).to_le_bytes());
    }
    bytes.extend([cells, 0]);
    part("last character", &bytes)
}

pub fn open_string(bytes_since_it_began: usize, string: &[u8]) -> Change {
    let bytes = [
        [1].as_slice(),
        &as_8_bytes(bytes_since_it_began),
        &with_its_length(string),
    ]
    .concat();
    part("reader: open string", &bytes)
}

pub fn directory(host: &[u8], path: &[u8]) -> Change {
    let bytes = [
        [1].as_slice(),
        &with_its_length(host),
        &with_its_length(path),
    ]
    .concat();
    part("directory", &bytes)
}

pub fn text_that_waits(text: &[u8]) -> Change {
    part("copied text", &when_it_is_there(&with_its_length(text)))
}

pub fn statuses(count_of_reports: usize, records: &[Vec<u8>]) -> Change {
    let counts = [
        as_8_bytes(count_of_reports).as_slice(),
        &as_4_bytes(records.len()),
    ]
    .concat();
    part("statuses", &[counts, records.concat()].concat())
}

pub fn record(id: &[u8], what_it_says: &[u8], counts: (usize, usize)) -> Vec<u8> {
    [
        with_its_length(id).as_slice(),
        what_it_says,
        &as_8_bytes(counts.0),
        &as_8_bytes(counts.1),
    ]
    .concat()
}

pub fn idle_record(id: &[u8], counts: (usize, usize)) -> Vec<u8> {
    record(id, &idle_with(&NO_TITLE_AND_NO_MESSAGE), counts)
}

pub fn idle_with(title_and_message: &[u8]) -> Vec<u8> {
    [&IDLE, title_and_message, &[WITH_THE_APP_FROM_ABOVE]].concat()
}

pub fn with_an_app(app: &[u8], where_it_is_from: u8) -> Vec<u8> {
    [
        [0, 0, 0, 1].as_slice(),
        &with_its_length(app),
        &NO_TITLE_AND_NO_MESSAGE,
        &[where_it_is_from],
    ]
    .concat()
}

pub fn only_record(what_it_says: &[u8]) -> Change {
    statuses(1, &[record(b"", what_it_says, (1, 1))])
}

pub fn record_named(id: &[u8]) -> Change {
    statuses(1, &[idle_record(id, (1, 1))])
}

pub fn title_of_the_record(title: &[u8]) -> Change {
    let title = when_it_is_there(&with_its_length(title));
    only_record(&idle_with(&[title.as_slice(), &[0]].concat()))
}

pub fn message_of_the_record(message: &[u8]) -> Change {
    let message = when_it_is_there(&with_its_length(message));
    only_record(&idle_with(&[[0].as_slice(), &message].concat()))
}

pub fn is_refused(state: &[u8]) -> bool {
    match Terminal::read_the_state(state) {
        Ok(_) => false,
        Err(failure) => {
            assert_eq!(failure, Failure::StateNotRead);
            true
        }
    }
}
