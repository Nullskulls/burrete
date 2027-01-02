use macroquad::color::Color;
use macroquad::rand::{ChooseRandom, gen_range};
use std::fmt;

pub const BURETTE_CAPACITY: f32 = 50.0;
pub const MAX_BURETTE_START: f32 = 5.0;
pub const MIN_NEEDED: f32 = 10.0;
pub const MAX_NEEDED: f32 = BURETTE_CAPACITY - MAX_BURETTE_START; // 45

pub enum IdentifierColors {
    Blue,
    Yellow,
    Red,
    PaleGreen,
    Clear,
    Pink,
    Orange,
    Purple,
}

impl IdentifierColors {
    pub fn get_rgba(self) -> Color {
        match self {
            IdentifierColors::Blue => Color::from_rgba(59, 119, 212, 255),
            IdentifierColors::Yellow => Color::from_rgba(242, 201, 76, 255),
            IdentifierColors::Red => Color::from_rgba(214, 69, 65, 255),
            IdentifierColors::PaleGreen => Color::from_rgba(153, 201, 143, 255),
            IdentifierColors::Clear => Color::from_rgba(214, 232, 238, 90),
            IdentifierColors::Pink => Color::from_rgba(236, 72, 153, 255),
            IdentifierColors::Orange => Color::from_rgba(239, 134, 54, 255),
            IdentifierColors::Purple => Color::from_rgba(126, 87, 194, 255),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Identifiers {
    Phenolphthalein,
    MethylOrange,
    BromothymolBlue,
    Litmus,
}

impl Identifiers {
    const IDENTIFIERS: [Identifiers; 4] = [
        Identifiers::Phenolphthalein,
        Identifiers::MethylOrange,
        Identifiers::BromothymolBlue,
        Identifiers::Litmus,
    ];

    pub fn random() -> Self {
        *Self::IDENTIFIERS.choose().unwrap()
    }

    pub fn get_neutral_color(self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Clear,
            Identifiers::MethylOrange => IdentifierColors::Orange,
            Identifiers::BromothymolBlue => IdentifierColors::PaleGreen,
            Identifiers::Litmus => IdentifierColors::Purple,
        }
    }

    pub fn get_acidic_color(self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Clear,
            Identifiers::MethylOrange => IdentifierColors::Red,
            Identifiers::BromothymolBlue => IdentifierColors::Yellow,
            Identifiers::Litmus => IdentifierColors::Red,
        }
    }

    pub fn get_basic_color(self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Pink,
            Identifiers::MethylOrange => IdentifierColors::Yellow,
            Identifiers::BromothymolBlue => IdentifierColors::Blue,
            Identifiers::Litmus => IdentifierColors::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CompoundAnions {
    Phosphate,
    Sulphate,
    Sulphide,
    Sulphite,
    Carbonate,
    Bicarbonate,
    Nitrate,
    Nitrite,
    Chloride,
    Bromide,
    Iodide,
    Hydroxide,
}

impl CompoundAnions {
    // Declare all Anions so we can pick from them randomly
    const ANIONS: [CompoundAnions; 8] = [
        CompoundAnions::Sulphate,
        CompoundAnions::Carbonate,
        CompoundAnions::Bicarbonate,
        CompoundAnions::Nitrate,
        CompoundAnions::Chloride,
        CompoundAnions::Bromide,
        CompoundAnions::Iodide,
        CompoundAnions::Hydroxide,
    ];

    const STRONG_ACID_ANIONS: [CompoundAnions; 5] = [
        CompoundAnions::Chloride,
        CompoundAnions::Sulphate,
        CompoundAnions::Bromide,
        CompoundAnions::Nitrate,
        CompoundAnions::Iodide,
    ];

    pub fn is_acidic(self) -> bool {
        match self {
            CompoundAnions::Chloride => true,
            CompoundAnions::Bromide => true,
            CompoundAnions::Iodide => true,
            CompoundAnions::Nitrate => true,
            CompoundAnions::Sulphate => true,
            _ => false,
        }
    }

    pub fn get_molar_mass(self) -> f32 {
        match self {
            CompoundAnions::Phosphate => 95.0,
            CompoundAnions::Sulphate => 96.0,
            CompoundAnions::Sulphide => 32.0,
            CompoundAnions::Sulphite => 80.0,
            CompoundAnions::Carbonate => 60.0,
            CompoundAnions::Bicarbonate => 61.0,
            CompoundAnions::Nitrate => 62.0,
            CompoundAnions::Nitrite => 46.0,
            CompoundAnions::Chloride => 35.5,
            CompoundAnions::Bromide => 80.0,
            CompoundAnions::Iodide => 127.0,
            CompoundAnions::Hydroxide => 17.0,
        }
    }

    pub fn get_valency(self) -> u32 {
        match self {
            CompoundAnions::Phosphate => 3,
            CompoundAnions::Sulphate => 2,
            CompoundAnions::Sulphide => 2,
            CompoundAnions::Sulphite => 2,
            CompoundAnions::Carbonate => 2,
            _ => 1,
        }
    }

    pub fn is_compound(self) -> bool {
        match self {
            CompoundAnions::Phosphate => true,
            CompoundAnions::Sulphate => true,
            CompoundAnions::Sulphite => true,
            CompoundAnions::Nitrite => true,
            CompoundAnions::Nitrate => true,
            CompoundAnions::Bicarbonate => true,
            CompoundAnions::Carbonate => true,
            CompoundAnions::Hydroxide => true,
            _ => false,
        }
    }

    pub fn random() -> Self {
        *Self::ANIONS.choose().unwrap()
    }

    pub fn random_acidic_anion() -> Self {
        *Self::STRONG_ACID_ANIONS.choose().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompoundCations {
    Sodium,
    Potassium,
    Barium,
    Hydrogen,
}

impl CompoundCations {
    const CATIONS: [CompoundCations; 3] = [
        CompoundCations::Sodium,
        CompoundCations::Potassium,
        CompoundCations::Barium,
    ];

    pub fn get_valency(self) -> u32 {
        match self {
            CompoundCations::Sodium => 1,
            CompoundCations::Potassium => 1,
            CompoundCations::Hydrogen => 1,
            CompoundCations::Barium => 2,
        }
    }

    pub fn get_molar_mass(self) -> f32 {
        match self {
            CompoundCations::Sodium => 23.0,
            CompoundCations::Potassium => 39.0,
            CompoundCations::Barium => 137.0,
            CompoundCations::Hydrogen => 1.0,
        }
    }

    pub fn random() -> Self {
        *Self::CATIONS.choose().unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Compound {
    pub cation: CompoundCations,
    pub anion: CompoundAnions,
}

impl Compound {
    pub fn new_salt() -> Self {
        let rolled_anion = CompoundAnions::random();
        let rolled_cation = if rolled_anion.is_acidic() {
            CompoundCations::Hydrogen
        } else {
            CompoundCations::random()
        };

        Self {
            cation: rolled_cation,
            anion: rolled_anion,
        }
    }

    pub fn new_titrant(salt: Compound) -> Self {
        if salt.anion.is_acidic() {
            Self {
                anion: CompoundAnions::Hydroxide,
                cation: CompoundCations::random(),
            }
        } else {
            Self {
                anion: CompoundAnions::random_acidic_anion(),
                cation: CompoundCations::Hydrogen,
            }
        }
    }

    pub fn get_hydrogen_count(self) -> u32 {
        if self.cation == CompoundCations::Hydrogen {
            self.cation.get_valency() * self.get_cation_count()
        } else {
            self.anion.get_valency() * self.get_anion_count()
        }
    }

    pub fn get_molar_mass(self) -> f32 {
        self.cation.get_molar_mass() * self.get_cation_count() as f32
            + self.anion.get_molar_mass() * self.get_anion_count() as f32
    }

    pub fn get_anion_count(self) -> u32 {
        if self.cation.get_valency() != self.anion.get_valency() {
            self.cation.get_valency()
        } else {
            1
        }
    }

    pub fn get_cation_count(self) -> u32 {
        if self.cation.get_valency() != self.anion.get_valency() {
            self.anion.get_valency()
        } else {
            1
        }
    }
}

fn subscript(n: u32) -> char {
    char::from_u32(0x2080 + n).unwrap()
}

impl fmt::Display for CompoundCations {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CompoundCations::Sodium => write!(f, "Na"),
            CompoundCations::Potassium => write!(f, "K"),
            CompoundCations::Barium => write!(f, "Ba"),
            CompoundCations::Hydrogen => write!(f, "H"),
        }
    }
}

impl fmt::Display for CompoundAnions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CompoundAnions::Chloride => write!(f, "Cl"),
            CompoundAnions::Bromide => write!(f, "Br"),
            CompoundAnions::Iodide => write!(f, "I"),
            CompoundAnions::Hydroxide => write!(f, "OH"),
            CompoundAnions::Sulphate => write!(f, "SO₄"),
            CompoundAnions::Sulphite => write!(f, "SO₃"),
            CompoundAnions::Sulphide => write!(f, "S"),
            CompoundAnions::Phosphate => write!(f, "PO₄"),
            CompoundAnions::Carbonate => write!(f, "CO₃"),
            CompoundAnions::Bicarbonate => write!(f, "HCO₃"),
            CompoundAnions::Nitrate => write!(f, "NO₃"),
            CompoundAnions::Nitrite => write!(f, "NO₂"),
        }
    }
}

impl fmt::Display for Compound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let anion_needs_brackets = self.anion.is_compound() && self.get_anion_count() > 1;

        write!(f, "{}", self.cation)?;
        if self.get_cation_count() > 1 {
            write!(f, "{}", subscript(self.get_cation_count()))?;
        }

        if anion_needs_brackets {
            write!(f, "(")?;
        }

        write!(f, "{}", self.anion)?;

        if anion_needs_brackets {
            write!(f, ")")?;
        }

        if self.get_anion_count() > 1 {
            write!(f, "{}", subscript(self.get_anion_count()))?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Solution {
    pub compound: Compound,
    pub volume: f32,
    pub molarity: f32,
}

impl Solution {
    pub fn total_h(self) -> f32 {
        self.molarity * self.volume * self.compound.get_hydrogen_count() as f32
    }
    pub fn titration_volume_needed(self, titrant: Solution) -> f32 {
        self.total_h() / (titrant.molarity * titrant.compound.get_hydrogen_count() as f32)
    }

    pub fn roll_salt() -> Self {
        Self {
            compound: Compound::new_salt(),
            molarity: gen_range(5, 21) as f32 / 100.0,
            volume: gen_range(2, 6) as f32 * 5.0,
        }
    }

    pub fn roll_titrant_molarity(titrant: Compound, flask: Solution) -> f32 {
        let titrant_h = titrant.get_hydrogen_count() as f32;
        let cap = if titrant.cation == CompoundCations::Barium {
            20
        } else {
            50
        };

        let floor = (flask.total_h() / (MAX_NEEDED * titrant_h) * 100.0).ceil() as u32;
        let ceil = (flask.total_h() / (MIN_NEEDED * titrant_h) * 100.0).floor() as u32;
        gen_range(floor, ceil.min(cap) + 1) as f32 / 100.0
    }

    pub fn roll_titrant(flask: Solution) -> Self {
        let titrant_compound = Compound::new_titrant(flask.compound);
        Self {
            compound: titrant_compound,
            molarity: Self::roll_titrant_molarity(titrant_compound, flask),
            volume: BURETTE_CAPACITY,
        }
    }
}
