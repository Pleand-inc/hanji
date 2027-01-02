use std::fmt;
use std::fs;
use std::io::{self, Cursor};
use std::process::ExitCode;

use hanji_window::icon::{
    self, Picture, SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS, resource_file_of,
};
use png::{BitDepth, ColorType, Decoder, DecodingError, Encoder, EncodingError, Transformations};

const PICTURE: &str = "bundle/icon.png";
const RESOURCE_FILE: &str = "crates/hanji-window/hanji.res";
const PICTURE_OF_THE_NOTIFICATIONS: &str = "crates/hanji-window/hanji.png";

enum Failure {
    NotRead(io::Error),
    NoPicture(DecodingError),
    AnotherForm(ColorType, BitDepth),
    TooManyBytes,
    NotTaken(icon::Failure),
    NotMade(EncodingError),
    NotWritten(&'static str, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(cause) => write!(formatter, "{PICTURE} was not read: {cause}"),
            Self::NoPicture(cause) => write!(formatter, "{PICTURE} is no whole picture: {cause}"),
            Self::AnotherForm(colors, bits) => write!(
                formatter,
                "{PICTURE} does not hold 8 bits for each of red, green and blue: \
                 it is {colors:?} with {bits:?}"
            ),
            Self::TooManyBytes => write!(formatter, "{PICTURE} is too large to be read"),
            Self::NotTaken(cause) => write!(formatter, "{PICTURE} was not taken: {cause}"),
            Self::NotMade(cause) => {
                write!(
                    formatter,
                    "{PICTURE_OF_THE_NOTIFICATIONS} was not made: {cause}"
                )
            }
            Self::NotWritten(file, cause) => write!(formatter, "{file} was not written: {cause}"),
        }
    }
}

impl From<DecodingError> for Failure {
    fn from(cause: DecodingError) -> Self {
        Self::NoPicture(cause)
    }
}

impl From<EncodingError> for Failure {
    fn from(cause: EncodingError) -> Self {
        Self::NotMade(cause)
    }
}

impl From<icon::Failure> for Failure {
    fn from(cause: icon::Failure) -> Self {
        Self::NotTaken(cause)
    }
}

fn picture_in(file: &[u8]) -> Result<Picture, Failure> {
    let mut decoder = Decoder::new(Cursor::new(file));
    decoder.set_transformations(Transformations::ALPHA);
    let mut reader = decoder.read_info()?;
    let (colors, bits) = (reader.info().color_type, reader.info().bit_depth);
    let holds_red_green_and_blue = matches!(colors, ColorType::Rgb | ColorType::Rgba);
    if !holds_red_green_and_blue || bits != BitDepth::Eight {
        return Err(Failure::AnotherForm(colors, bits));
    }
    let count = reader.output_buffer_size().ok_or(Failure::TooManyBytes)?;
    let mut bytes = vec![0; count];
    reader.next_frame(&mut bytes)?;
    reader.finish()?;
    let (dots, _) = bytes.as_chunks();
    Ok(Picture::of(reader.info().size(), dots.to_vec())?)
}

fn picture_of_the_notifications(picture: &Picture) -> Result<Vec<u8>, Failure> {
    let dots = picture.scaled_to(SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS)?;
    let side = u32::from(SIDE_OF_THE_PICTURE_OF_THE_NOTIFICATIONS);
    let mut file = Vec::new();
    let mut encoder = Encoder::new(&mut file, side, side);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(dots.as_flattened())?;
    writer.finish()?;
    Ok(file)
}

fn write_into(file: &'static str, bytes: &[u8]) -> Result<(), Failure> {
    fs::write(file, bytes).map_err(|cause| Failure::NotWritten(file, cause))
}

fn write_the_icon() -> Result<(), Failure> {
    let picture = picture_in(&fs::read(PICTURE).map_err(Failure::NotRead)?)?;
    let resources = resource_file_of(&picture)?;
    let of_the_notifications = picture_of_the_notifications(&picture)?;
    write_into(RESOURCE_FILE, &resources)?;
    write_into(PICTURE_OF_THE_NOTIFICATIONS, &of_the_notifications)
}

fn main() -> ExitCode {
    match write_the_icon() {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
