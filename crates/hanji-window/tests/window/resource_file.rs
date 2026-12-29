#![cfg(test)]

const PLACE_OF_THE_KIND: usize = 10;
const PLACE_OF_THE_NUMBER: usize = 14;
const BYTES_OF_A_HEAD: usize = 32;
const BYTES_TO_WHICH_AN_ENTRY_IS_FILLED: usize = 4;

pub struct Entry {
    pub kind: u16,
    pub number: u16,
    pub data: Vec<u8>,
}

fn entry_at(file: &[u8], start: usize) -> Entry {
    let long_at = |place: usize| {
        let bytes = file[start + place..start + place + 4].try_into().unwrap();
        usize::try_from(u32::from_le_bytes(bytes)).unwrap()
    };
    let short_at = |place: usize| {
        let bytes = file[start + place..start + place + 2].try_into().unwrap();
        u16::from_le_bytes(bytes)
    };
    assert_eq!(long_at(4), BYTES_OF_A_HEAD);
    let data = start + BYTES_OF_A_HEAD;
    Entry {
        kind: short_at(PLACE_OF_THE_KIND),
        number: short_at(PLACE_OF_THE_NUMBER),
        data: file[data..data + long_at(0)].to_vec(),
    }
}

pub fn entries_of(file: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut start = 0;
    while start < file.len() {
        let entry = entry_at(file, start);
        start += BYTES_OF_A_HEAD + entry.data.len();
        start = start.next_multiple_of(BYTES_TO_WHICH_AN_ENTRY_IS_FILLED);
        entries.push(entry);
    }
    entries
}
