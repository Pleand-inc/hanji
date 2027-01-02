#![cfg(test)]

use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output};

use png::{BitDepth, ColorType, Decoder, Encoder, Info};

use crate::icon::{held_in, with_the_side};
use crate::resource_file::entries_of;

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const PICTURE: &str = "bundle/icon.png";
const RESOURCE_FILE: &str = "crates/hanji-window/hanji.res";
const PICTURE_OF_THE_NOTIFICATIONS: &str = "crates/hanji-window/hanji.png";
const SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS: u16 = 256;
const BYTES_OF_TOO_LARGE_A_PICTURE: usize = 50_000;
const FILE_BEFORE: &[u8] = b"the file as it was";
const SIDE: u32 = 1_024;
const KIND_OF_A_PICTURE: u16 = 3;
const BYTES_OF_THE_END_OF_A_PICTURE: usize = 12;
const LIGHT: [u8; 3] = [250, 240, 230];

struct Folder {
    place: PathBuf,
}

impl Folder {
    fn with_the_picture(name: &str, picture: Option<&[u8]>) -> Self {
        let place = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("hanji-icon-{}-{name}", process::id()));
        let folder = Self { place };
        for file in [PICTURE, RESOURCE_FILE] {
            fs::create_dir_all(folder.place.join(file).parent().unwrap()).unwrap();
        }
        for file in [RESOURCE_FILE, PICTURE_OF_THE_NOTIFICATIONS] {
            fs::write(folder.place.join(file), FILE_BEFORE).unwrap();
        }
        if let Some(picture) = picture {
            fs::write(folder.place.join(PICTURE), picture).unwrap();
        }
        folder
    }

    fn runs_the_command(&self) -> Output {
        let programs = Path::new(env!("CARGO_BIN_EXE_hanji")).parent().unwrap();
        let command = programs
            .join("examples")
            .join(format!("write_the_icon{EXE_SUFFIX}"));
        assert!(command.is_file(), "build the examples before these tests");
        Command::new(command)
            .current_dir(&self.place)
            .output()
            .unwrap()
    }

    fn resource_file(&self) -> Vec<u8> {
        fs::read(self.place.join(RESOURCE_FILE)).unwrap()
    }

    fn picture_of_the_notifications(&self) -> Vec<u8> {
        fs::read(self.place.join(PICTURE_OF_THE_NOTIFICATIONS)).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.place).unwrap_or_default();
    }
}

fn file_of_the_repository(name: &str) -> Vec<u8> {
    fs::read(Path::new(REPOSITORY).join(name)).unwrap()
}

fn resource_file_made_from(name: &str, picture: &[u8]) -> Vec<u8> {
    let folder = Folder::with_the_picture(name, Some(picture));
    let said = folder.runs_the_command();
    assert!(said.status.success(), "{said:?}");
    folder.resource_file()
}

fn picture_file(info: Info<'static>, bytes_of_a_dot: &[u8]) -> Vec<u8> {
    let count = usize::try_from(info.width * info.height).unwrap();
    picture_file_with(info, &bytes_of_a_dot.repeat(count))
}

fn picture_file_with(info: Info<'static>, bytes: &[u8]) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    let encoder = Encoder::with_info(&mut file, info).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(bytes).unwrap();
    writer.finish().unwrap();
    file.into_inner()
}

fn form((width, height): (u32, u32), color_type: ColorType) -> Info<'static> {
    let mut info = Info::with_size(width, height);
    info.color_type = color_type;
    info
}

fn picture_with_a_half_transparent_dot() -> Vec<u8> {
    let info = form((SIDE, SIDE), ColorType::Rgba);
    let count = usize::try_from(SIDE * SIDE).unwrap();
    let mut bytes = [255; 4].repeat(count);
    *bytes.last_mut().unwrap() = 128;
    picture_file_with(info, &bytes)
}

fn picture_whose_color_is_marked_as_transparent() -> Vec<u8> {
    let mut info = form((SIDE, SIDE), ColorType::Rgb);
    info.trns = Some(LIGHT.into_iter().flat_map(|value| [0, value]).collect());
    picture_file(info, &LIGHT)
}

fn picture_of_16_bits() -> Vec<u8> {
    let mut info = form((SIDE, SIDE), ColorType::Rgb);
    info.bit_depth = BitDepth::Sixteen;
    picture_file(info, &[255; 6])
}

#[test]
fn the_command_makes_the_resource_file_that_the_repository_holds() {
    let made = resource_file_made_from("of-the-repository", &file_of_the_repository(PICTURE));
    assert!(
        made == file_of_the_repository(RESOURCE_FILE),
        "make {RESOURCE_FILE} again with the command write_the_icon"
    );
}

fn dots_in(file: &[u8]) -> Vec<[u8; 4]> {
    let mut reader = Decoder::new(Cursor::new(file)).read_info().unwrap();
    let side = u32::from(SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS);
    assert_eq!(reader.info().size(), (side, side));
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut bytes).unwrap();
    bytes.as_chunks().0.to_vec()
}

#[test]
fn the_command_makes_the_picture_of_the_notifications_from_the_same_dots() {
    let name = "of-the-notifications";
    let folder = Folder::with_the_picture(name, Some(&file_of_the_repository(PICTURE)));
    fs::remove_file(folder.place.join(PICTURE_OF_THE_NOTIFICATIONS)).unwrap();
    assert!(folder.runs_the_command().status.success());
    let made = folder.picture_of_the_notifications();
    assert!(made.len() < BYTES_OF_TOO_LARGE_A_PICTURE);
    let of_the_repository = file_of_the_repository(PICTURE_OF_THE_NOTIFICATIONS);
    assert!(
        dots_in(&made) == dots_in(&of_the_repository),
        "make {PICTURE_OF_THE_NOTIFICATIONS} again with the command write_the_icon"
    );
    let entries = entries_of(&folder.resource_file()).into_iter();
    let pictures: Vec<_> = entries
        .filter(|entry| entry.kind == KIND_OF_A_PICTURE)
        .map(|entry| held_in(&entry.data))
        .collect();
    let side = usize::from(SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS);
    assert!(
        dots_in(&made) == with_the_side(&pictures, side).dots,
        "{PICTURE_OF_THE_NOTIFICATIONS} and {RESOURCE_FILE} hold two pictures"
    );
}

#[test]
fn the_resource_file_begins_with_an_empty_entry_and_then_a_picture() {
    let made = resource_file_made_from("start", &file_of_the_repository(PICTURE));
    let start = [0, 0, 0, 0, 32, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0];
    assert_eq!(made[..16], start);
    assert_eq!(made[16..32], [0; 16]);
    assert_eq!(entries_of(&made)[1].kind, KIND_OF_A_PICTURE);
}

#[test]
fn a_picture_without_a_channel_for_the_cover_gives_the_file_of_the_opaque_one_with_it() {
    let whole = (SIDE, SIDE);
    let [red, green, blue] = LIGHT;
    let without = picture_file(form(whole, ColorType::Rgb), &LIGHT);
    let with = picture_file(form(whole, ColorType::Rgba), &[red, green, blue, 255]);
    let made = resource_file_made_from("without-a-cover", &without);
    assert!(made == resource_file_made_from("with-a-cover", &with));
}

#[test]
fn a_picture_that_cannot_be_used_ends_the_command_with_an_error_and_leaves_the_file() {
    let whole = file_of_the_repository(PICTURE);
    let small = form((512, 512), ColorType::Rgb);
    let low = form((SIDE, 512), ColorType::Rgb);
    let of_grays = form((SIDE, SIDE), ColorType::Grayscale);
    let pictures = [
        ("missing", None),
        ("half", Some(whole[..whole.len() / 2].to_vec())),
        (
            "without-its-end",
            Some(whole[..whole.len() - BYTES_OF_THE_END_OF_A_PICTURE].to_vec()),
        ),
        ("small", Some(picture_file(small, &LIGHT))),
        ("low", Some(picture_file(low, &LIGHT))),
        (
            "half-transparent",
            Some(picture_with_a_half_transparent_dot()),
        ),
        (
            "transparent-color",
            Some(picture_whose_color_is_marked_as_transparent()),
        ),
        ("16-bits", Some(picture_of_16_bits())),
        ("grays", Some(picture_file(of_grays, &[255]))),
    ];
    for (name, picture) in pictures {
        let folder = Folder::with_the_picture(name, picture.as_deref());
        let said = folder.runs_the_command();
        let error = String::from_utf8_lossy(&said.stderr);
        println!("{name}: {error}");
        assert!(!said.status.success(), "{name}");
        assert!(error.contains(PICTURE), "{name}: {error}");
        assert_eq!(folder.resource_file(), FILE_BEFORE, "{name}");
        assert_eq!(folder.picture_of_the_notifications(), FILE_BEFORE, "{name}");
    }
}
