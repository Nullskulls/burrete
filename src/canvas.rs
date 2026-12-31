use crate::chem::*;
use macroquad::color::Color;

const EGGSHELL: Color = Color::from_rgba(240, 234, 214, 255); // probably too dark

enum Screen{
    Question,
    Practical
}

struct Canvas  {
    showing: Screen,
    identifier: Identifiers,
    burette_start: f32,
    burette_used: f32,
    salt: Salt,
}