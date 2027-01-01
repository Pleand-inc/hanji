use std::fmt::{self, Display, Formatter};

use crate::drawn_node::{DrawnNode, Ground};
use crate::drawn_shape::Shape;
use crate::pipe::picture::{TextAlign, TextLook};
use crate::pipe::shape::{Area, Color, Point, Size};

const FONT_OF_MACOS: &str = "-apple-system,system-ui,sans-serif";
const FONT_WITHOUT_THE_FAMILIES: &str = "ui-monospace,monospace";
const PARTS_OF_A_SIGN_IN_ITS_THICKNESS: f32 = 8.0;
const THINNEST_SIGN: f32 = 1.0;
const PRESSED_NODE: &str = ".takes-a-click:active:hover\
                            :not(:has(.takes-a-click:active,.takes-a-click:hover))";

#[derive(Clone, PartialEq, Debug)]
pub struct Document {
    pub title: String,
    pub size: Size,
    pub background: Color,
    pub families: Vec<String>,
    pub node: Option<DrawnNode>,
}

fn escaped(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            _ => escaped.push(letter),
        }
    }
    escaped
}

fn letter_in_a_style(letter: char) -> String {
    if letter.is_ascii_alphanumeric() || " -_".contains(letter) || !letter.is_ascii() {
        letter.to_string()
    } else {
        format!("\\{:x} ", u32::from(letter))
    }
}

fn quoted_in_a_style(text: &str) -> String {
    let letters: String = text.chars().map(letter_in_a_style).collect();
    format!("\"{letters}\"")
}

fn color_written(color: Color) -> String {
    let Color {
        red,
        green,
        blue,
        alpha,
    } = color;
    if alpha == u8::MAX {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
    }
}

fn corners(radius: f32) -> String {
    if radius > 0.0 {
        format!(";border-radius:{radius}px")
    } else {
        String::new()
    }
}

fn start_of(area: Area) -> Point {
    Point {
        x: area.x,
        y: area.y,
    }
}

fn place(area: Area, origin: Point) -> String {
    format!(
        "left:{}px;top:{}px;width:{}px;height:{}px",
        area.x - origin.x,
        area.y - origin.y,
        area.width,
        area.height
    )
}

fn text_drawn(
    (text, look, align): (&str, TextLook, TextAlign),
    place: &str,
    (height, color): (f32, Color),
) -> String {
    let class = if look.is_in_the_font_of_the_terminal {
        "text terminal"
    } else {
        "text"
    };
    let weight = if look.is_bold { 700 } else { 400 };
    let align = match align {
        TextAlign::Start => "",
        TextAlign::Center => ";text-align:center",
        TextAlign::End => ";text-align:end",
    };
    format!(
        "<div class=\"{class}\" style=\"{place};font-size:{}px;font-weight:{weight};\
         line-height:{height}px;color:{}{align}\">{}</div>\n",
        look.size,
        color_written(color),
        escaped(text)
    )
}

fn sign_drawn(area: Area, origin: Point, color: Color) -> String {
    let size = area.width.min(area.height);
    let square = Area {
        x: area.x + (area.width - size) / 2.0,
        y: area.y + (area.height - size) / 2.0,
        width: size,
        height: size,
    };
    let thickness = (size / PARTS_OF_A_SIGN_IN_ITS_THICKNESS).max(THINNEST_SIGN);
    let color = color_written(color);
    format!(
        "<div class=\"sign\" style=\"{};border-width:{thickness}px;\
         border-color:transparent {color} {color}\"></div>\n",
        place(square, origin)
    )
}

fn shape_drawn(shape: &Shape, origin: Point) -> String {
    match shape {
        Shape::Fill {
            area,
            radius,
            color,
        } => format!(
            "<div style=\"{};background:{}{}\"></div>\n",
            place(*area, origin),
            color_written(*color),
            corners(*radius)
        ),
        Shape::Outline {
            area,
            radius,
            color,
            thickness,
        } => format!(
            "<div style=\"{};border:{thickness}px solid {}{}\"></div>\n",
            place(*area, origin),
            color_written(*color),
            corners(*radius)
        ),
        Shape::Text {
            area,
            look,
            align,
            color,
            text,
        } => text_drawn(
            (text, *look, *align),
            &place(*area, origin),
            (area.height, *color),
        ),
        Shape::TurningSign { area, color } => sign_drawn(*area, origin, *color),
        Shape::Group { area, shapes } => format!(
            "<div class=\"cut\" style=\"{}\">\n{}</div>\n",
            place(*area, origin),
            shapes_drawn(shapes, start_of(*area))
        ),
        Shape::Field(_) | Shape::TerminalSample(_) => String::new(),
    }
}

fn shapes_drawn(shapes: &[Shape], origin: Point) -> String {
    let shapes = shapes.iter();
    shapes.map(|shape| shape_drawn(shape, origin)).collect()
}

fn ground_drawn(ground: Ground, size: Size) -> String {
    let place = place(Area::at_the_origin(size), Point::default());
    let fill = |(class, color): (&str, Color)| {
        format!(
            "<div class=\"{class}\" style=\"{place};background:{}{}\"></div>\n",
            color_written(color),
            corners(ground.radius)
        )
    };
    let class_at_rest = if ground.under_the_pointer.is_some() {
        "ground at-rest"
    } else {
        "ground"
    };
    let grounds = [
        ("ground pressed", ground.pressed),
        (class_at_rest, ground.at_rest),
        ("ground under-the-pointer", ground.under_the_pointer),
    ];
    let grounds = grounds.into_iter();
    grounds
        .filter_map(|(class, color)| Some(fill((class, color?))))
        .collect()
}

fn name_read(label: Option<&String>) -> String {
    label
        .filter(|label| !label.is_empty())
        .map_or_default(|label| format!(" role=\"group\" aria-label=\"{}\"", escaped(label)))
}

fn node_drawn(node: &DrawnNode, around: Point) -> String {
    let DrawnNode {
        area,
        label,
        takes_a_click,
        ground,
        shapes,
        inside,
    } = node;
    let origin = start_of(*area);
    let size = Size {
        width: area.width,
        height: area.height,
    };
    let inside: String = inside.iter().map(|node| node_drawn(node, origin)).collect();
    let class = if *takes_a_click {
        "node cut takes-a-click"
    } else {
        "node cut"
    };
    format!(
        "<div class=\"{class}\"{} style=\"{}\">\n{}{}{inside}</div>\n",
        name_read(label.as_ref()),
        place(*area, around),
        ground_drawn(*ground, size),
        shapes_drawn(shapes, origin)
    )
}

impl Document {
    fn style(&self) -> String {
        let Size { width, height } = self.size;
        let background = color_written(self.background);
        let families = self.families.iter();
        let families: Vec<String> = families
            .map(|family| quoted_in_a_style(family))
            .chain([FONT_WITHOUT_THE_FAMILIES.to_owned()])
            .collect();
        let families = families.join(",");
        [
            format!(
                "body{{position:relative;margin:0;width:{width}px;height:{height}px;\
                 background:{background}}}"
            ),
            "div{position:absolute;box-sizing:border-box}".to_owned(),
            ".cut{overflow:clip}".to_owned(),
            ".pressed,.under-the-pointer,.node:hover>.at-rest{display:none}".to_owned(),
            ".node:hover>.under-the-pointer{display:block}".to_owned(),
            format!("{PRESSED_NODE}>.pressed{{display:block}}"),
            format!("{PRESSED_NODE}>.pressed~.ground{{display:none}}"),
            format!(
                ".text{{overflow:hidden;white-space:pre;text-overflow:ellipsis;\
                 font-family:{FONT_OF_MACOS}}}"
            ),
            format!(".terminal{{font-family:{families}}}"),
            ".sign{border-style:solid;border-radius:50%;transform:rotate(-45deg)}".to_owned(),
        ]
        .join("\n")
    }
}

impl Display for Document {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        let node = self.node.iter();
        let node: String = node
            .map(|node| node_drawn(node, Point::default()))
            .collect();
        write!(
            out,
            "<!DOCTYPE html>\n<html lang=\"ko\">\n<head>\n<meta charset=\"utf-8\">\n\
             <title>{}</title>\n<style>\n{}\n</style>\n</head>\n<body>\n{node}</body>\n</html>",
            escaped(&self.title),
            self.style()
        )
    }
}
