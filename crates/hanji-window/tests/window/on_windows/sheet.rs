#![cfg(test)]

use hanji_configuration::pipe::order::FontOrder;
use hanji_configuration::pipe::picture::{Item, Picture};
use hanji_configuration::pipe::shape::{Area, Color, Size};
use hanji_window::windows::faces::Faces;
use hanji_window::windows::painter::Painter;
use windows_canvas::{DrawingSession, GpuDevice, Result};

const WIDTH: u16 = 320;
const HEIGHT: u16 = 200;
pub const SIZE: Size = Size {
    width: 320.0,
    height: 200.0,
};
pub const BASE: Color = Color {
    red: 10,
    green: 20,
    blue: 30,
    alpha: 255,
};
pub const RED: Color = Color {
    red: 255,
    green: 0,
    blue: 0,
    alpha: 255,
};

pub struct Sheet {
    pixels: Vec<u8>,
}

pub fn faces(families: &[&str], size: f32) -> Faces {
    faces_at((families, size), 1.0)
}

pub fn faces_at((families, size): (&[&str], f32), scale: f32) -> Faces {
    let order = FontOrder {
        number: 5,
        size,
        families: families.iter().map(ToString::to_string).collect(),
    };
    Faces::of(&order, scale).unwrap()
}

impl Sheet {
    pub fn drawn_by(draw: impl FnOnce(&DrawingSession<'_>) -> Result<()>) -> Self {
        let device = GpuDevice::new_or_warp().unwrap();
        let target = device
            .create_render_target(WIDTH.into(), HEIGHT.into())
            .unwrap();
        target.draw(draw).unwrap();
        Self {
            pixels: target.read_pixels().unwrap(),
        }
    }

    pub fn with(items: Vec<Item>) -> Self {
        Self::written_in(faces(&[], 20.0), items)
    }

    pub fn written_in(faces: Faces, items: Vec<Item>) -> Self {
        Self::on_the_ground(BASE, (faces, items))
    }

    pub fn on_the_ground(base: Color, (faces, items): (Faces, Vec<Item>)) -> Self {
        let picture = Picture {
            size: SIZE,
            base,
            items,
        };
        let mut painter = Painter::with(faces);
        Self::drawn_by(|session| painter.draw(&picture, session))
    }

    pub fn color_at(&self, column: u16, row: u16) -> Color {
        let start = (usize::from(row) * usize::from(WIDTH) + usize::from(column)) * 4;
        Color {
            blue: self.pixels[start],
            green: self.pixels[start + 1],
            red: self.pixels[start + 2],
            alpha: self.pixels[start + 3],
        }
    }

    pub fn places_apart_from(&self, color: Color) -> Vec<(u16, u16)> {
        (0..HEIGHT)
            .flat_map(|row| (0..WIDTH).map(move |column| (column, row)))
            .filter(|(column, row)| self.color_at(*column, *row) != color)
            .collect()
    }

    pub fn ink(&self) -> Vec<(u16, u16)> {
        self.places_apart_from(BASE)
    }
}

pub fn are_in(places: &[(u16, u16)], area: Area) -> bool {
    let is_in = |(column, row): &(u16, u16)| {
        let (x, y) = (f32::from(*column), f32::from(*row));
        area.x <= x && x < area.x + area.width && area.y <= y && y < area.y + area.height
    };
    !places.is_empty() && places.iter().all(is_in)
}
