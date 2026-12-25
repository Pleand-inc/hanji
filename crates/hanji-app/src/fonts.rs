use crate::drawing::grid::Grid;
use crate::pipe::order::{FontOrder, Order};
use crate::pipe::told::Metrics;

pub const POINTS_WITHOUT_A_SETTING: f32 = 14.0;
const POINTS_OF_A_STEP: f32 = 1.0;
const FEWEST_POINTS: f32 = 6.0;
const MOST_POINTS: f32 = 72.0;
const FONT_OF_THE_SYSTEM: &str = "시스템";

#[derive(Clone, PartialEq, Debug, Default)]
pub struct FontOptions {
    pub families: Vec<String>,
    pub size: Option<f32>,
}

impl FontOptions {
    fn points(&self) -> f32 {
        self.size.unwrap_or(POINTS_WITHOUT_A_SETTING)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Fonts {
    options: FontOptions,
    size: f32,
    number: u32,
    is_told: bool,
    is_a_missing_family_to_be_told: bool,
    metrics: Option<Metrics>,
}

impl Default for Fonts {
    fn default() -> Self {
        Self {
            options: FontOptions::default(),
            size: POINTS_WITHOUT_A_SETTING,
            number: 0,
            is_told: false,
            is_a_missing_family_to_be_told: true,
            metrics: None,
        }
    }
}

impl Fonts {
    pub fn describe(&mut self, options: FontOptions) {
        if options.size != self.options.size {
            self.size = options.points();
        }
        self.options = options;
        self.is_told = false;
        self.is_a_missing_family_to_be_told = true;
    }

    pub fn make_the_text_larger(&mut self) {
        self.set_the_size(self.size + POINTS_OF_A_STEP);
    }

    pub fn make_the_text_smaller(&mut self) {
        self.set_the_size(self.size - POINTS_OF_A_STEP);
    }

    pub fn go_back_to_the_described_size(&mut self) {
        self.set_the_size(self.options.points());
    }

    pub fn set_the_size(&mut self, size: f32) {
        self.size = size.clamp(FEWEST_POINTS, MOST_POINTS);
        self.is_told = false;
    }

    #[must_use]
    pub fn size(&self) -> f32 {
        self.size
    }

    pub fn order(&mut self) -> Option<Order> {
        if self.is_told {
            return None;
        }
        self.is_told = true;
        self.number = self.number.wrapping_add(1);
        Some(Order::UseFonts(FontOrder {
            number: self.number,
            size: self.size,
            families: self.options.families.clone(),
        }))
    }

    pub fn take(&mut self, metrics: Metrics) {
        self.metrics = Some(metrics);
    }

    fn metrics_of_the_last_order(&self) -> Option<&Metrics> {
        self.metrics
            .as_ref()
            .filter(|metrics| self.is_told && metrics.number == self.number)
    }

    #[must_use]
    pub fn are_measured(&self) -> bool {
        self.metrics_of_the_last_order().is_some()
    }

    #[must_use]
    pub fn grid(&self, scale: f32) -> Option<Grid> {
        Grid::at_the_scale(scale, self.metrics_of_the_last_order()?)
    }

    #[must_use]
    pub fn height_of_a_line_of_macos(&self, size: f32) -> Option<f32> {
        Some(self.metrics_of_the_last_order()?.line_of_macos * size)
    }

    #[must_use]
    pub fn height_of_a_line_of_the_terminal(&self, size: f32) -> Option<f32> {
        Some(self.metrics_of_the_last_order()?.line_of_the_terminal * size)
    }

    pub fn notice_of_a_missing_family(&mut self) -> Option<String> {
        if !self.is_a_missing_family_to_be_told {
            return None;
        }
        let in_use = &self.metrics_of_the_last_order()?.families_in_use;
        let families = &self.options.families;
        let missing: Vec<&str> = families
            .iter()
            .filter(|family| !in_use.contains(family))
            .map(String::as_str)
            .collect();
        let next_installed = families
            .iter()
            .skip_while(|family| in_use.contains(family))
            .find(|family| in_use.contains(family));
        let in_its_place = if missing.len() == families.len() {
            in_use.first()
        } else {
            next_installed
        };
        let in_its_place = in_its_place.map_or(FONT_OF_THE_SYSTEM, String::as_str);
        let notice = (!missing.is_empty()).then(|| sentence_on(&missing, in_its_place));
        self.is_a_missing_family_to_be_told = false;
        notice
    }
}

fn sentence_on(missing: &[&str], in_its_place: &str) -> String {
    let missing = missing.join(", ");
    format!("{missing} 글꼴을 찾지 못해서 {in_its_place} 글꼴로 보여 주고 있어요")
}
