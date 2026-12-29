#![cfg(test)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::stage::{
    APP, FILES_OF_THE_CONSOLE_HOST, HANJI, HOLDER, file_of_the_console_host_beside_the_programs,
    program_that_was_built,
};

const FOLDER_OF_THE_PROGRAMS: &str = "HANJI_PROGRAMS_OF_THE_TEST";

const LIBRARIES_OF_WINDOWS: [&str; 26] = [
    "advapi32.dll",
    "api-ms-win-core-synch-l1-2-0.dll",
    "api-ms-win-core-winrt-error-l1-1-0.dll",
    "api-ms-win-core-winrt-l1-1-0.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "comctl32.dll",
    "coremessaging.dll",
    "d2d1.dll",
    "d3d11.dll",
    "dwmapi.dll",
    "dwrite.dll",
    "dxgi.dll",
    "gdi32.dll",
    "kernel32.dll",
    "ntdll.dll",
    "ole32.dll",
    "oleaut32.dll",
    "rpcrt4.dll",
    "shell32.dll",
    "shlwapi.dll",
    "user32.dll",
    "userenv.dll",
    "uxtheme.dll",
    "version.dll",
    "ws2_32.dll",
];

const BEGINNINGS_OF_THE_SETS_OF_WINDOWS: [&str; 2] = ["api-ms-win-", "ext-ms-win-"];
const MORE_LIBRARIES_OF_WINDOWS_FOR_THE_CONSOLE_HOST: [&str; 6] = [
    "d3dcompiler_47.dll",
    "icu.dll",
    "imm32.dll",
    "propsys.dll",
    "usp10.dll",
    "winmm.dll",
];

const PLACE_OF_THE_PLACE_OF_THE_HEADER: usize = 0x3C;
const COUNT_OF_SECTIONS_IN_THE_HEADER: usize = 0x06;
const SIZE_OF_THE_SECOND_HEADER_IN_THE_HEADER: usize = 0x14;
const SECOND_HEADER_IN_THE_HEADER: usize = 0x18;
const TABLES_IN_THE_SECOND_HEADER: usize = 0x70;
const MARK_OF_A_PROGRAM_OF_64_BITS: usize = 0x20B;
const SIZE_OF_A_SECTION: usize = 40;

struct TableOfLibraries {
    number: usize,
    size_of_an_entry: usize,
    name_in_an_entry: usize,
}

const LOADED_AT_THE_START: TableOfLibraries = TableOfLibraries {
    number: 1,
    size_of_an_entry: 20,
    name_in_an_entry: 12,
};
const LOADED_AT_THE_FIRST_USE: TableOfLibraries = TableOfLibraries {
    number: 13,
    size_of_an_entry: 32,
    name_in_an_entry: 4,
};

struct Section {
    address: usize,
    size: usize,
    place: usize,
}

struct Program {
    bytes: Vec<u8>,
}

impl Program {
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

    fn libraries_in(&self, table: &TableOfLibraries) -> Vec<String> {
        let second_header = self.header() + SECOND_HEADER_IN_THE_HEADER;
        assert_eq!(self.short_at(second_header), MARK_OF_A_PROGRAM_OF_64_BITS);
        let address = self.long_at(second_header + TABLES_IN_THE_SECOND_HEADER + table.number * 8);
        if address == 0 {
            return Vec::new();
        }
        (self.place_of(address)..self.bytes.len())
            .step_by(table.size_of_an_entry)
            .map(|entry| self.long_at(entry + table.name_in_an_entry))
            .take_while(|name| *name != 0)
            .map(|name| self.text_at(self.place_of(name)).to_lowercase())
            .collect()
    }
}

fn libraries_that_are_loaded_by(program: &Path) -> Vec<String> {
    let program = Program {
        bytes: fs::read(program).unwrap(),
    };
    [LOADED_AT_THE_START, LOADED_AT_THE_FIRST_USE]
        .iter()
        .flat_map(|table| program.libraries_in(table))
        .collect()
}

#[test]
fn each_program_loads_libraries_that_windows_has_without_anything_installed_and_no_other() {
    let folder = env::var_os(FOLDER_OF_THE_PROGRAMS).map(PathBuf::from);
    for name in [HANJI, APP, HOLDER] {
        let program = folder
            .as_ref()
            .map_or_else(|| program_that_was_built(name), |folder| folder.join(name));
        let libraries = libraries_that_are_loaded_by(&program);
        assert!(
            libraries.iter().any(|library| library == "kernel32.dll"),
            "{name} loads {libraries:?}"
        );
        let others: Vec<&String> = libraries
            .iter()
            .filter(|library| !LIBRARIES_OF_WINDOWS.contains(&library.as_str()))
            .collect();
        assert!(others.is_empty(), "{name} loads {others:?}");
    }
}

fn is_of_windows(library: &str) -> bool {
    let mut beginnings = BEGINNINGS_OF_THE_SETS_OF_WINDOWS.iter();
    LIBRARIES_OF_WINDOWS.contains(&library)
        || MORE_LIBRARIES_OF_WINDOWS_FOR_THE_CONSOLE_HOST.contains(&library)
        || beginnings.any(|beginning| library.starts_with(beginning))
}

fn libraries_of_the_console_host(folder: Option<&PathBuf>, name: &str) -> Vec<String> {
    let file = folder.map_or_else(
        || file_of_the_console_host_beside_the_programs(name),
        |folder| folder.join(name),
    );
    libraries_that_are_loaded_by(&file)
}

#[test]
fn the_console_host_loads_libraries_that_windows_has_without_anything_installed_and_no_other() {
    let folder = env::var_os(FOLDER_OF_THE_PROGRAMS).map(PathBuf::from);
    let loaded =
        FILES_OF_THE_CONSOLE_HOST.map(|name| libraries_of_the_console_host(folder.as_ref(), name));
    assert!(
        loaded.iter().all(|libraries| !libraries.is_empty()),
        "{loaded:?}"
    );
    let others: Vec<&String> = loaded
        .iter()
        .flatten()
        .filter(|library| !is_of_windows(library))
        .collect();
    assert!(others.is_empty(), "the console host loads {others:?}");
}
