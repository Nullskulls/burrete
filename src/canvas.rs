use crate::chem::*;
use macroquad::color::Color;

const EGGSHELL: Color = Color::from_rgba(240, 234, 214, 255); // probably too dark

#[derive(Debug, Clone, Copy)]
enum Screen{
    Question,
    Practical,
}

#[derive(Debug, Clone, Copy)]
struct Canvas  {
    game_over: bool,
    is_tutorial_passed: bool,
    showing: Screen,
    salt: Compound,
    identifier: Identifiers,
    titrant: Compound,
    burette_start: f32,
    burette_used: f32,
    current_level: u32,
}
impl Canvas {
 pub fn new() -> Self {
     let starter_salt = Compound {
         cation: CompoundCations::Sodium,
         anion: CompoundAnions::Hydroxide,
     };

     let starter_titrant = Compound {
         cation: CompoundCations::Hydrogen,
         anion: CompoundAnions::Chloride,
     };

    Self {
        game_over: false,
        is_tutorial_passed: false,
        showing: Screen::Question,
        identifier: Identifiers::Phenolphthalein,
        burette_start: 0.0,
        burette_used: 0.0,
        salt: starter_salt,
        titrant: starter_titrant,
        current_level: 0,
    }
 }
}