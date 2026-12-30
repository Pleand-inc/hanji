#![cfg(test)]

use std::env;
use std::fs;
use std::path::Path;

use winsafe::{CoInitializeEx, SHGetFileInfo, co};

use crate::file_of_a_program::{FileOfAProgram, Resource};
use crate::resource_file::{Entry, entries_of};
use crate::room::Room;
use crate::stage::{APP, ENCLAVE, HANJI, HOLDER, answer_of_powershell, program_that_was_built};
use crate::three_programs::picture::Picture;
use crate::three_programs::sheet::side_of_the_icon_in;

const RESOURCE_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../hanji-window/hanji.res");
const KIND_OF_A_PICTURE: u16 = 3;
const KIND_OF_AN_ICON: u16 = 14;
const SIDES: [u32; 10] = [16, 20, 24, 30, 32, 36, 40, 48, 64, 256];
const PLACE_OF_THE_SIDE: usize = 4;

fn of_the_kind(entries: &[Entry], kind: u16) -> Vec<(usize, &[u8])> {
    let entries = entries.iter().filter(|entry| entry.kind == kind);
    entries
        .map(|entry| (usize::from(entry.number), entry.data.as_slice()))
        .collect()
}

fn with_their_numbers(resources: &[Resource]) -> Vec<(usize, &[u8])> {
    let resources = resources.iter();
    resources
        .map(|resource| (resource.number, resource.bytes.as_slice()))
        .collect()
}

fn side_of(picture: &Resource) -> u32 {
    let bytes = &picture.bytes[PLACE_OF_THE_SIDE..PLACE_OF_THE_SIDE + 4];
    u32::from_le_bytes(bytes.try_into().unwrap())
}

#[test]
fn each_program_that_was_built_holds_the_icon_of_the_repository_and_no_other() {
    let entries = entries_of(&fs::read(RESOURCE_FILE).unwrap());
    for name in [HANJI, APP, HOLDER, ENCLAVE] {
        let program = FileOfAProgram::at(&program_that_was_built(name));
        let icons = program.resources_of_the_kind(KIND_OF_AN_ICON);
        let pictures = program.resources_of_the_kind(KIND_OF_A_PICTURE);
        assert_eq!(icons.len(), 1, "{name}");
        assert!(
            with_their_numbers(&icons) == of_the_kind(&entries, KIND_OF_AN_ICON),
            "{name} holds another icon"
        );
        let sides: Vec<u32> = pictures.iter().map(side_of).collect();
        assert_eq!(sides, SIDES, "{name}");
        assert!(
            with_their_numbers(&pictures) == of_the_kind(&entries, KIND_OF_A_PICTURE),
            "{name} holds other pictures"
        );
    }
}

fn icon_that_windows_gives_for(program: &Path, size: co::SHGFI, file: &Path) -> (String, Picture) {
    let (_, found) = SHGetFileInfo(
        program.to_str().unwrap(),
        co::FILE_ATTRIBUTE::default(),
        co::SHGFI::ICON | size,
    )
    .unwrap();
    let handle = found.hIcon.ptr().addr();
    let place = file.display();
    let own_size = answer_of_powershell(&format!(
        "Add-Type -AssemblyName System.Drawing
        $icon = [System.Drawing.Icon]::FromHandle([IntPtr][long]{handle})
        $picture = New-Object System.Drawing.Bitmap $icon.Width, $icon.Height
        $drawing = [System.Drawing.Graphics]::FromImage($picture)
        $drawing.Clear([System.Drawing.Color]::White)
        $drawing.DrawIcon($icon, 0, 0)
        $drawing.Dispose()
        $picture.Save('{place}', [System.Drawing.Imaging.ImageFormat]::Bmp)
        '{{0}} by {{1}}' -f $icon.Width, $icon.Height"
    ));
    (own_size, Picture::in_the_file(file))
}

#[test]
fn windows_gives_the_sheet_with_the_sign_for_the_file_of_each_program() {
    let com = CoInitializeEx(co::COINIT::APARTMENTTHREADED).unwrap();
    let room = Room::for_the_test("app-icons-of-files");
    let file = room.at("icon.bmp");
    let without_an_icon = env::current_exe().unwrap();
    for (size, side) in [(co::SHGFI::SMALLICON, 16), (co::SHGFI::LARGEICON, 32)] {
        let (_, of_no_icon) = icon_that_windows_gives_for(&without_an_icon, size, &file);
        assert_eq!(side_of_the_icon_in(&of_no_icon), None);
        for name in [HANJI, APP, HOLDER, ENCLAVE] {
            let program = program_that_was_built(name);
            let (own_size, icon) = icon_that_windows_gives_for(&program, size, &file);
            assert_eq!(own_size, format!("{side} by {side}"), "{name}");
            let colors = icon.most_used_colors();
            assert_eq!(side_of_the_icon_in(&icon), Some(side), "{name}: {colors:?}");
            assert!(icon != of_no_icon, "{name}");
        }
    }
    drop(com);
}
