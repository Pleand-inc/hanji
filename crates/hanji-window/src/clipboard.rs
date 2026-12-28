use hanji_configuration::pipe::told::Clipboard;

const PLACE_OF_THE_START_OF_THE_PATHS: usize = 0;
const PLACE_OF_WHETHER_THE_PATHS_ARE_IN_UTF_16: usize = 16;

#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Content {
    pub files: Option<Vec<u8>>,
    pub text: Option<Vec<u8>>,
}

impl Content {
    #[must_use]
    pub fn answer(&self, most_bytes: u32) -> Clipboard {
        let files = self.files.as_deref().map_or_default(files_in);
        if !files.is_empty() {
            let bytes = files.iter().map(String::len).sum();
            let is_a_list = u16::try_from(files.len()).is_ok();
            return if is_a_list && fits(bytes, most_bytes) {
                Clipboard::Files(files)
            } else {
                Clipboard::MoreThanAskedFor
            };
        }
        match self.text.as_deref().map(text_in) {
            Some(text) if fits(text.len(), most_bytes) => Clipboard::Text(text),
            Some(_) => Clipboard::MoreThanAskedFor,
            None => Clipboard::NeitherTextNorFiles,
        }
    }
}

fn fits(bytes: usize, most_bytes: u32) -> bool {
    u32::try_from(bytes).is_ok_and(|bytes| bytes <= most_bytes)
}

#[must_use]
pub fn bytes_of(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

#[must_use]
pub fn text_in(bytes: &[u8]) -> String {
    texts_in(bytes).into_iter().next().unwrap_or_default()
}

#[must_use]
pub fn files_in(bytes: &[u8]) -> Vec<String> {
    paths_behind_the_header(bytes).map_or_default(texts_in)
}

fn paths_behind_the_header(bytes: &[u8]) -> Option<&[u8]> {
    let start = usize::try_from(number_at(PLACE_OF_THE_START_OF_THE_PATHS, bytes)?).ok()?;
    let is_in_utf_16 = number_at(PLACE_OF_WHETHER_THE_PATHS_ARE_IN_UTF_16, bytes)? != 0;
    bytes.get(start..).filter(|_| is_in_utf_16)
}

fn number_at(place: usize, bytes: &[u8]) -> Option<u32> {
    let number = bytes.get(place..)?.first_chunk()?;
    Some(u32::from_le_bytes(*number))
}

fn texts_in(bytes: &[u8]) -> Vec<String> {
    let (units, _) = bytes.as_chunks();
    let units: Vec<u16> = units.iter().copied().map(u16::from_le_bytes).collect();
    units
        .split(|unit| *unit == 0)
        .take_while(|text| !text.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}
