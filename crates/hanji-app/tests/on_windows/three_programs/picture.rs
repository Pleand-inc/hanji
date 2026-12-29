#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use winsafe::{GetSystemMetrics, RECT, co};

use crate::stage::answer_of_powershell;

const PLACE_OF_THE_START: usize = 10;
const PLACE_OF_THE_WIDTH: usize = 18;
const PLACE_OF_THE_BITS: usize = 28;
const BITS_OF_A_PIXEL: u16 = 32;
const BYTES_OF_A_PIXEL: usize = 4;
const COLORS_THAT_ARE_TOLD: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(PartialEq, Eq)]
pub struct Picture {
    rows: Vec<Vec<Rgb>>,
}

pub struct KeptAtTheEnd {
    pub file: PathBuf,
}

fn save_the_screen(area: RECT, file: &Path, format: &str) {
    let (left, top) = (area.left, area.top);
    let (width, height) = (area.right - left, area.bottom - top);
    let file = file.display();
    answer_of_powershell(&format!(
        "Add-Type -AssemblyName System.Drawing
        $picture = New-Object System.Drawing.Bitmap {width}, {height}
        $drawing = [System.Drawing.Graphics]::FromImage($picture)
        $drawing.CopyFromScreen({left}, {top}, 0, 0, $picture.Size)
        $picture.Save('{file}', [System.Drawing.Imaging.ImageFormat]::{format})"
    ));
}

impl Picture {
    pub fn of(area: RECT, file: &Path) -> Self {
        save_the_screen(area, file, "Bmp");
        Self::in_the_file(file)
    }

    pub fn in_the_file(file: &Path) -> Self {
        let bytes = fs::read(file).unwrap();
        let number_at = |place: usize| {
            let number = u32::from_le_bytes(bytes[place..place + 4].try_into().unwrap());
            usize::try_from(number).unwrap()
        };
        let place = PLACE_OF_THE_BITS;
        let bits = u16::from_le_bytes(bytes[place..place + 2].try_into().unwrap());
        assert_eq!(bits, BITS_OF_A_PIXEL);
        let bytes_of_a_row = number_at(PLACE_OF_THE_WIDTH) * BYTES_OF_A_PIXEL;
        let rows_from_the_lowest = bytes[number_at(PLACE_OF_THE_START)..]
            .chunks_exact(bytes_of_a_row)
            .map(|row| {
                let (pixels, _) = row.as_chunks::<BYTES_OF_A_PIXEL>();
                pixels
                    .iter()
                    .map(|[blue, green, red, _]| Rgb(*red, *green, *blue))
                    .collect()
            });
        let mut rows: Vec<Vec<Rgb>> = rows_from_the_lowest.collect();
        rows.reverse();
        Self { rows }
    }

    pub fn at(&self, x: usize, y: usize) -> Rgb {
        self.rows[y][x]
    }

    pub fn width(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    pub fn part(&self, columns: Range<usize>, heights: Range<usize>) -> Vec<Vec<Rgb>> {
        let rows = self.rows[heights].iter();
        rows.map(|row| row[columns.clone()].to_vec()).collect()
    }

    pub fn colors_from_left_to_right_at(&self, y: usize) -> Vec<Rgb> {
        let mut colors = self.rows[y].clone();
        colors.dedup();
        colors
    }

    pub fn count(&self, is_counted: impl Fn(Rgb) -> bool) -> usize {
        let pixels = self.rows.iter().flatten();
        pixels.filter(|color| is_counted(**color)).count()
    }

    pub fn most_used_colors(&self) -> Vec<(usize, Rgb)> {
        let mut counts: BTreeMap<Rgb, usize> = BTreeMap::new();
        for color in self.rows.iter().flatten() {
            *counts.entry(*color).or_default() += 1;
        }
        let mut colors: Vec<(usize, Rgb)> = counts
            .into_iter()
            .map(|(color, count)| (count, color))
            .collect();
        colors.sort_unstable();
        colors.reverse();
        colors.truncate(COLORS_THAT_ARE_TOLD);
        colors
    }
}

impl Drop for KeptAtTheEnd {
    fn drop(&mut self) {
        let screen = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(co::SM::CXSCREEN),
            bottom: GetSystemMetrics(co::SM::CYSCREEN),
        };
        save_the_screen(screen, &self.file, "Png");
    }
}
