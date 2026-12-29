#![cfg(test)]

use std::fs;
use std::path::Path;

const PLACE_OF_THE_PLACE_OF_THE_HEADER: usize = 0x3C;
const COUNT_OF_SECTIONS_IN_THE_HEADER: usize = 0x06;
const SIZE_OF_THE_SECOND_HEADER_IN_THE_HEADER: usize = 0x14;
const SECOND_HEADER_IN_THE_HEADER: usize = 0x18;
const TABLES_IN_THE_SECOND_HEADER: usize = 0x70;
const MARK_OF_A_PROGRAM_OF_64_BITS: usize = 0x20B;
const SIZE_OF_A_SECTION: usize = 40;

const NUMBER_OF_THE_TABLE_OF_RESOURCES: usize = 2;
const COUNT_OF_NAMES_IN_A_LIST: usize = 12;
const COUNT_OF_NUMBERS_IN_A_LIST: usize = 14;
const HEAD_OF_A_LIST: usize = 16;
const SIZE_OF_A_LINE_IN_A_LIST: usize = 8;
const MARK_OF_A_LIST_BELOW: usize = 0x8000_0000;

pub struct TableOfLibraries {
    number: usize,
    size_of_an_entry: usize,
    name_in_an_entry: usize,
}

pub const LOADED_AT_THE_START: TableOfLibraries = TableOfLibraries {
    number: 1,
    size_of_an_entry: 20,
    name_in_an_entry: 12,
};
pub const LOADED_AT_THE_FIRST_USE: TableOfLibraries = TableOfLibraries {
    number: 13,
    size_of_an_entry: 32,
    name_in_an_entry: 4,
};

struct Section {
    address: usize,
    size: usize,
    place: usize,
}

pub struct Resource {
    pub number: usize,
    pub bytes: Vec<u8>,
}

pub struct FileOfAProgram {
    bytes: Vec<u8>,
}

impl FileOfAProgram {
    pub fn at(place: &Path) -> Self {
        Self {
            bytes: fs::read(place).unwrap(),
        }
    }

    fn short_at(&self, place: usize) -> usize {
        let bytes = self.bytes[place..place + 2].try_into().unwrap();
        usize::from(u16::from_le_bytes(bytes))
    }

    fn long_at(&self, place: usize) -> usize {
        let bytes = self.bytes[place..place + 4].try_into().unwrap();
        usize::try_from(u32::from_le_bytes(bytes)).unwrap()
    }

    fn header(&self) -> usize {
        self.long_at(PLACE_OF_THE_PLACE_OF_THE_HEADER)
    }

    fn sections(&self) -> Vec<Section> {
        let header = self.header();
        let size_of_the_second = self.short_at(header + SIZE_OF_THE_SECOND_HEADER_IN_THE_HEADER);
        let first = header + SECOND_HEADER_IN_THE_HEADER + size_of_the_second;
        let count = self.short_at(header + COUNT_OF_SECTIONS_IN_THE_HEADER);
        (0..count)
            .map(|number| first + number * SIZE_OF_A_SECTION)
            .map(|section| Section {
                address: self.long_at(section + 12),
                size: self.long_at(section + 16),
                place: self.long_at(section + 20),
            })
            .collect()
    }

    fn place_of(&self, address: usize) -> usize {
        let sections = self.sections();
        let holder = sections
            .iter()
            .find(|section| (section.address..section.address + section.size).contains(&address))
            .unwrap();
        address - holder.address + holder.place
    }

    fn text_at(&self, place: usize) -> String {
        let bytes = self.bytes[place..].iter().take_while(|byte| **byte != 0);
        String::from_utf8(bytes.copied().collect()).unwrap()
    }

    fn place_of_the_table(&self, number: usize) -> Option<usize> {
        let second_header = self.header() + SECOND_HEADER_IN_THE_HEADER;
        assert_eq!(self.short_at(second_header), MARK_OF_A_PROGRAM_OF_64_BITS);
        let address = self.long_at(second_header + TABLES_IN_THE_SECOND_HEADER + number * 8);
        (address != 0).then(|| self.place_of(address))
    }

    pub fn libraries_in(&self, table: &TableOfLibraries) -> Vec<String> {
        let Some(place) = self.place_of_the_table(table.number) else {
            return Vec::new();
        };
        (place..self.bytes.len())
            .step_by(table.size_of_an_entry)
            .map(|entry| self.long_at(entry + table.name_in_an_entry))
            .take_while(|name| *name != 0)
            .map(|name| self.text_at(self.place_of(name)).to_lowercase())
            .collect()
    }

    fn lines_of_the_list(&self, start: usize, list: usize) -> Vec<(usize, usize)> {
        let of_the_names = self.short_at(list + COUNT_OF_NAMES_IN_A_LIST);
        let of_the_numbers = self.short_at(list + COUNT_OF_NUMBERS_IN_A_LIST);
        (0..of_the_names + of_the_numbers)
            .map(|line| list + HEAD_OF_A_LIST + line * SIZE_OF_A_LINE_IN_A_LIST)
            .map(|line| {
                let below = self.long_at(line + 4) & !MARK_OF_A_LIST_BELOW;
                (self.long_at(line), start + below)
            })
            .collect()
    }

    fn bytes_of_the_resource(&self, line: usize) -> Vec<u8> {
        let place = self.place_of(self.long_at(line));
        self.bytes[place..place + self.long_at(line + 4)].to_vec()
    }

    pub fn resources_of_the_kind(&self, kind: u16) -> Vec<Resource> {
        let Some(start) = self.place_of_the_table(NUMBER_OF_THE_TABLE_OF_RESOURCES) else {
            return Vec::new();
        };
        let kinds = self.lines_of_the_list(start, start).into_iter();
        kinds
            .filter(|(held, _)| *held == usize::from(kind))
            .flat_map(|(_, numbers)| self.lines_of_the_list(start, numbers))
            .flat_map(|(number, languages)| {
                let languages = self.lines_of_the_list(start, languages).into_iter();
                languages.map(move |(_, line)| (number, line))
            })
            .map(|(number, line)| Resource {
                number,
                bytes: self.bytes_of_the_resource(line),
            })
            .collect()
    }
}
