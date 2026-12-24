use crate::pipe::fault::NotWritten;
use crate::pipe::frame::framed;
use crate::pipe::shape::{Area, Color, Point, Size};

#[derive(Default)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub fn byte(&mut self, byte: u8) {
        self.bytes.push(byte);
    }

    pub fn number_of_2_bytes(&mut self, number: u16) {
        self.bytes.extend(number.to_le_bytes());
    }

    pub fn number_of_4_bytes(&mut self, number: u32) {
        self.bytes.extend(number.to_le_bytes());
    }

    pub fn length(&mut self, length: f32) {
        self.bytes.extend(length.to_le_bytes());
    }

    pub fn flag(&mut self, flag: bool) {
        self.byte(u8::from(flag));
    }

    pub fn text(&mut self, text: &str) -> Result<(), NotWritten> {
        let Ok(length) = u32::try_from(text.len()) else {
            return Err(NotWritten::TextTooLong(text.len()));
        };
        self.number_of_4_bytes(length);
        self.bytes.extend(text.as_bytes());
        Ok(())
    }

    pub fn short_text(&mut self, text: &str) -> Result<(), NotWritten> {
        let Ok(length) = u16::try_from(text.len()) else {
            return Err(NotWritten::TextTooLong(text.len()));
        };
        self.number_of_2_bytes(length);
        self.bytes.extend(text.as_bytes());
        Ok(())
    }

    pub fn count(&mut self, count: usize) -> Result<(), NotWritten> {
        let Ok(named) = u16::try_from(count) else {
            return Err(NotWritten::TooManyEntries(count));
        };
        self.number_of_2_bytes(named);
        Ok(())
    }

    pub fn list<Entry>(
        &mut self,
        entries: &[Entry],
        write: impl Fn(&mut Self, &Entry) -> Result<(), NotWritten>,
    ) -> Result<(), NotWritten> {
        self.count(entries.len())?;
        entries.iter().try_for_each(|entry| write(self, entry))
    }

    pub fn point(&mut self, point: Point) {
        self.length(point.x);
        self.length(point.y);
    }

    pub fn size(&mut self, size: Size) {
        self.length(size.width);
        self.length(size.height);
    }

    pub fn area(&mut self, area: Area) {
        self.length(area.x);
        self.length(area.y);
        self.length(area.width);
        self.length(area.height);
    }

    pub fn color(&mut self, color: Color) {
        self.bytes
            .extend([color.red, color.green, color.blue, color.alpha]);
    }

    pub fn message(self, kind: u8) -> Result<Vec<u8>, NotWritten> {
        framed(kind, &self.bytes)
    }
}
