use macroquad::color::Color;
use macroquad::rand::ChooseRandom;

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
    Litmus
}

impl Identifiers {
    const IDENTIFIERS: [Identifiers; 4] = [
        Identifiers::Phenolphthalein,
        Identifiers::MethylOrange,
        Identifiers::BromothymolBlue,
        Identifiers::Litmus
    ];

    pub fn random() -> Self {
        *Self::IDENTIFIERS.choose().unwrap()
    }

    pub fn get_neutral_color (self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Clear,
            Identifiers::MethylOrange => IdentifierColors::Orange,
            Identifiers::BromothymolBlue => IdentifierColors::PaleGreen,
            Identifiers::Litmus => IdentifierColors::Purple,
        }
    }

    pub fn get_acidic_color (self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Clear,
            Identifiers::MethylOrange => IdentifierColors::Red,
            Identifiers::BromothymolBlue => IdentifierColors::Yellow,
            Identifiers::Litmus => IdentifierColors::Red
        }
    }

    pub fn get_basic_color (self) -> IdentifierColors {
        match self {
            Identifiers::Phenolphthalein => IdentifierColors::Pink,
            Identifiers::MethylOrange => IdentifierColors::Yellow,
            Identifiers::BromothymolBlue => IdentifierColors::Blue,
            Identifiers::Litmus => IdentifierColors::Blue,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SaltAnions {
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

impl SaltAnions {
    // Declare all Anions so we can pick from them randomly
    const ANIONS: [SaltAnions; 8] = [
        SaltAnions::Sulphate,
        SaltAnions::Carbonate,
        SaltAnions::Bicarbonate,
        SaltAnions::Nitrate,
        SaltAnions::Chloride,
        SaltAnions::Bromide,
        SaltAnions::Iodide,
        SaltAnions::Hydroxide,
    ];

    const STRONG_ACID_ANIONS: [SaltAnions; 5] = [
        SaltAnions::Chloride,
        SaltAnions::Sulphate,
        SaltAnions::Bromide,
        SaltAnions::Nitrate,
        SaltAnions::Iodide,
    ];

    pub fn is_acidic(self) -> bool {
        match self {
            SaltAnions::Chloride => true,
            SaltAnions::Bromide => true,
            SaltAnions::Iodide => true,
            SaltAnions::Nitrate => true,
            SaltAnions::Sulphate => true,
            _ => false,
        }
    }

    pub fn get_molar_mass(self) -> f32 {
        match self {
            SaltAnions::Phosphate => 95.0,
            SaltAnions::Sulphate => 96.0,
            SaltAnions::Sulphide => 32.0,
            SaltAnions::Sulphite => 80.0,
            SaltAnions::Carbonate => 60.0,
            SaltAnions::Bicarbonate => 61.0,
            SaltAnions::Nitrate => 62.0,
            SaltAnions::Nitrite => 46.0,
            SaltAnions::Chloride => 35.5,
            SaltAnions::Bromide => 80.0,
            SaltAnions::Iodide => 127.0,
            SaltAnions::Hydroxide => 17.0,
        }
    }

    pub fn get_valency(self) -> u32 {
        match self {
            SaltAnions::Phosphate => 3,
            SaltAnions::Sulphate => 2,
            SaltAnions::Sulphide => 2,
            SaltAnions::Sulphite => 2,
            SaltAnions::Carbonate => 2,
            _ => 1,
        }
    }

    pub fn random() -> Self {
        *Self::ANIONS.choose().unwrap()
    }

    pub fn random_acidic_anion() -> Self {
        *Self::STRONG_ACID_ANIONS.choose().unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SaltCations {
    Sodium,
    Potassium,
    Calcium,
    Barium,
    Magnesium,
    Hydrogen,
}

impl SaltCations {
    const CATIONS: [SaltCations; 5] = [
        SaltCations::Sodium,
        SaltCations::Potassium,
        SaltCations::Calcium,
        SaltCations::Barium,
        SaltCations::Magnesium
    ];

    pub fn get_valency(self) -> u32 {
        match self {
            SaltCations::Sodium => 1,
            SaltCations::Potassium => 1,
            SaltCations::Hydrogen => 1,
            _ => 2,
        }
    }

    pub fn  get_molar_mass(self) -> f32 {
        match self {
            SaltCations::Sodium => 23.0,
            SaltCations::Potassium => 39.0,
            SaltCations::Calcium => 40.0,
            SaltCations::Barium => 137.0,
            SaltCations::Magnesium => 24.0,
            _ => 1.0,
        }
    }

    pub fn random() -> Self {
        *Self::CATIONS.choose().unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Salt {
    pub cation: SaltCations,
    pub anion: SaltAnions,
}

impl Salt {
    pub fn new() -> Self {
        let rolled_anion = SaltAnions::random();
        Self {
            anion: rolled_anion,
            cation: if rolled_anion.is_acidic() {
                SaltCations::Hydrogen
            } else {
                SaltCations::random()
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Titrant {
    pub anion: SaltAnions,
    pub cation: SaltCations,
}


//TODO: Make sure you can't roll a non soluble titrant (P3)
impl Titrant {
    pub fn new(salt: Salt) -> Self {
        if salt.anion.is_acidic() {
            Self {
                anion: SaltAnions::Hydroxide,
                cation: SaltCations::random()
            }
        } else {
            Self {
                anion: SaltAnions::random_acidic_anion(),
                cation: SaltCations::Hydrogen
            }
        }
    }
}