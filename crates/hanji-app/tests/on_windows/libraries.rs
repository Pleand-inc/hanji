#![cfg(test)]

use std::env;
use std::path::{Path, PathBuf};

use crate::file_of_a_program::{FileOfAProgram, LOADED_AT_THE_FIRST_USE, LOADED_AT_THE_START};
use crate::stage::{
    APP, ENCLAVE, FILES_OF_THE_CONSOLE_HOST, HANJI, HOLDER,
    file_of_the_console_host_beside_the_programs, program_that_was_built,
};

const FOLDER_OF_THE_PROGRAMS: &str = "HANJI_PROGRAMS_OF_THE_TEST";

const LIBRARIES_OF_WINDOWS: [&str; 29] = [
    "advapi32.dll",
    "api-ms-win-core-synch-l1-2-0.dll",
    "api-ms-win-core-winrt-error-l1-1-0.dll",
    "api-ms-win-core-winrt-l1-1-0.dll",
    "bcrypt.dll",
    "bcryptprimitives.dll",
    "combase.dll",
    "comctl32.dll",
    "coremessaging.dll",
    "crypt32.dll",
    "d2d1.dll",
    "d3d11.dll",
    "dwmapi.dll",
    "dwrite.dll",
    "dxgi.dll",
    "gdi32.dll",
    "kernel32.dll",
    "ncrypt.dll",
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

fn libraries_that_are_loaded_by(program: &Path) -> Vec<String> {
    let program = FileOfAProgram::at(program);
    [LOADED_AT_THE_START, LOADED_AT_THE_FIRST_USE]
        .iter()
        .flat_map(|table| program.libraries_in(table))
        .collect()
}

#[test]
fn each_program_loads_libraries_that_windows_has_without_anything_installed_and_no_other() {
    let folder = env::var_os(FOLDER_OF_THE_PROGRAMS).map(PathBuf::from);
    for name in [HANJI, APP, HOLDER, ENCLAVE] {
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
