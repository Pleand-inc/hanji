use crate::document::Document;
use crate::drawing::Fault;
use crate::layers::Layers;
use crate::layout::{LinesOfOnePoint, Scrolls};
use crate::loading::Said;
use crate::pipe::told::Appearance;

pub const APPEARANCES: [(Appearance, &str); 2] =
    [(Appearance::Light, "light"), (Appearance::Dark, "dark")];

impl Layers {
    pub fn draw_the_example(
        &mut self,
        (name, appearance): (&str, Appearance),
        said: &mut Vec<Said>,
    ) -> Option<Result<Document, Box<Fault>>> {
        let built = self.build_the_example((name, appearance), said)?;
        Some(built.map(|built| {
            let plan = built.plan(LinesOfOnePoint::OF_THE_SYSTEM_FONT_AND_MENLO);
            let described = self.options.description();
            let colors = described.appearances.of(appearance);
            Document {
                title: name.to_owned(),
                size: plan.size,
                background: colors.background.opaque(),
                families: described.fonts.families,
                node: plan.drawn_node(&plan.layout(&Scrolls::default()), colors),
            }
        }))
    }
}
