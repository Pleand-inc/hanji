use hanji_configuration::pipe::order::FontOrder;
use hanji_configuration::pipe::picture::TextLook;
use hanji_configuration::pipe::told::Metrics;
use windows_text::{
    FontCollection, FontFace, FontFallback, FontStyle, FontWeight, LineSpacing, ParagraphAlignment,
    TextFormat, TextLayout, Trimming, WordWrapping,
};

use crate::cell::{Cell, FaceFacts};
use crate::families::{are_of_one_width, families_in_use};
use crate::signs::{other_family_for, signs_in};

const FAMILY_OF_THE_INTERFACE: &str = "Segoe UI";
const LETTER_THAT_GIVES_THE_WIDTH: char = 'M';
const LETTERS_THAT_DIFFER_MOST_IN_WIDTH: [char; 5] = ['i', 'l', 'M', 'W', '0'];

pub struct Faces {
    order: FontOrder,
    facts: FaceFacts,
    fallback: FontFallback,
    installed: FontCollection,
    pub scale: f32,
    pub cell: Cell,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lettering {
    OfTheTerminal,
    OfTheInterface,
}

impl Lettering {
    #[must_use]
    pub const fn of(look: TextLook) -> Self {
        if look.is_in_the_font_of_the_terminal {
            Self::OfTheTerminal
        } else {
            Self::OfTheInterface
        }
    }
}

impl Faces {
    #[must_use]
    pub fn of(order: &FontOrder, scale: f32) -> Option<Self> {
        let installed = FontCollection::system();
        let families = families_in_use(&order.families, |family| {
            regular_face(&installed, family).is_some()
        });
        let (first, others) = families.split_first()?;
        let facts = facts_of(&regular_face(&installed, first)?)?;
        let others: Vec<&str> = others.iter().map(String::as_str).collect();
        let fallback = FontFallback::new(&installed, &others);
        Some(Self {
            scale,
            cell: facts.cell_at(order.size * scale),
            facts,
            fallback,
            installed,
            order: FontOrder { families, ..*order },
        })
    }

    #[must_use]
    pub fn cell_at_the_scale(&self, scale: f32) -> Cell {
        self.facts.cell_at(self.order.size * scale)
    }

    #[must_use]
    pub fn at_the_scale(self, scale: f32) -> Self {
        Self {
            scale,
            cell: self.cell_at_the_scale(scale),
            ..self
        }
    }

    #[must_use]
    pub fn size_in_pixels(&self) -> f32 {
        self.order.size * self.scale
    }

    #[must_use]
    pub fn metrics(&self) -> Metrics {
        let interface = regular_face(&self.installed, FAMILY_OF_THE_INTERFACE);
        let interface = interface.as_ref().and_then(facts_of);
        Metrics {
            number: self.order.number,
            cell: self.cell.in_points(self.scale),
            width_in_pixels: self.cell.width,
            height_in_pixels: self.cell.height,
            line_of_macos: interface.unwrap_or(self.facts).height_of_a_line_at(1.0),
            line_of_the_terminal: self.facts.height_of_a_line_at(1.0),
            families_in_use: self.order.families.clone(),
        }
    }

    #[must_use]
    pub fn format_of_the_cells(&self, is_bold: bool, is_italic: bool) -> TextFormat {
        self.format_of_the_terminal(self.size_in_pixels(), is_bold)
            .with_style(if is_italic {
                FontStyle::Italic
            } else {
                FontStyle::Normal
            })
            .with_line_spacing(LineSpacing::Uniform {
                height: f32::from(self.cell.height),
                baseline: f32::from(self.cell.baseline),
            })
    }

    #[must_use]
    pub fn format_of_a_label(&self, look: TextLook) -> TextFormat {
        let size = look.size * self.scale;
        let format = match Lettering::of(look) {
            Lettering::OfTheTerminal => self.format_of_the_terminal(size, look.is_bold),
            Lettering::OfTheInterface => format_of_the_interface(size, look.is_bold),
        };
        format
            .with_trimming(Trimming::Character)
            .with_paragraph_alignment(ParagraphAlignment::Center)
    }

    #[must_use]
    pub fn laid(
        &self,
        (text, lettering): (&str, Lettering),
        (format, width, height): (&TextFormat, f32, f32),
    ) -> TextLayout {
        let mut layout = TextLayout::new(text, format, width.max(0.0), height.max(0.0));
        let of_the_interface = [FAMILY_OF_THE_INTERFACE.to_owned()];
        let families = match lettering {
            Lettering::OfTheTerminal => &self.order.families[..],
            Lettering::OfTheInterface => &of_the_interface,
        };
        let has_a_glyph = |family: &str, character| {
            regular_face(&self.installed, family)
                .is_some_and(|face| face.glyph_index(character).is_some())
        };
        for sign in signs_in(text) {
            if let Some(family) = other_family_for(&sign, families, has_a_glyph) {
                layout.set_font_family(sign.place, &family);
            }
        }
        layout
    }

    fn format_of_the_terminal(&self, size: f32, is_bold: bool) -> TextFormat {
        let family = self.order.families.first();
        TextFormat::new(family.map_or_default(String::as_str), size)
            .with_word_wrapping(WordWrapping::NoWrap)
            .with_weight(weight(is_bold))
            .with_fallback(&self.fallback)
    }
}

#[must_use]
pub fn families_of_one_width() -> Vec<String> {
    let installed = FontCollection::system();
    let mut families = installed.family_names();
    families.retain(|family| {
        regular_face(&installed, family).is_some_and(|face| has_letters_of_one_width(&face))
    });
    families.sort();
    families
}

fn has_letters_of_one_width(face: &FontFace) -> bool {
    are_of_one_width(&LETTERS_THAT_DIFFER_MOST_IN_WIDTH.map(|letter| {
        let glyph = face.glyph_index(letter)?;
        Some(face.glyph_metrics(glyph).advance_width)
    }))
}

#[must_use]
pub fn format_of_the_interface(size: f32, is_bold: bool) -> TextFormat {
    TextFormat::new(FAMILY_OF_THE_INTERFACE, size)
        .with_word_wrapping(WordWrapping::NoWrap)
        .with_weight(weight(is_bold))
}

fn weight(is_bold: bool) -> FontWeight {
    if is_bold {
        FontWeight::BOLD
    } else {
        FontWeight::NORMAL
    }
}

fn regular_face(installed: &FontCollection, family: &str) -> Option<FontFace> {
    installed.find(family, FontWeight::NORMAL, FontStyle::Normal)
}

fn facts_of(face: &FontFace) -> Option<FaceFacts> {
    let metrics = face.metrics();
    let letter = face.glyph_index(LETTER_THAT_GIVES_THE_WIDTH)?;
    let advance = face.glyph_metrics(letter).advance_width;
    Some(FaceFacts {
        units_of_the_size: metrics.design_units_per_em,
        ascent: metrics.ascent,
        descent: metrics.descent,
        gap: metrics.line_gap,
        advance: u16::try_from(advance).ok()?,
    })
}
