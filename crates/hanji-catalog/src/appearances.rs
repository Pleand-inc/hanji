use hanji_app::pipe::told::Appearance;

pub const APPEARANCES: [Appearance; 2] = [Appearance::Light, Appearance::Dark];

#[must_use]
pub fn told(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}
