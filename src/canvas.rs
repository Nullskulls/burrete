use crate::chem::*;
use macroquad::color::Color;

const EGGSHELL: Color = Color::from_rgba(240, 234, 214, 255); // probably too dark


struct Canvas  {
    identifier: Identifiers,
    burette_start: f32,
    burette_used: f32,
    salt: Salt
}