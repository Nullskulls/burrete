use macroquad::rand::ChooseRandom;

pub enum Identifiers {
    Phenolphthalein,
    MethylOrange,
    BromothymolBlue,
    Litmus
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
    const ANIONS: [SaltAnions; 12] = [
        SaltAnions::Phosphate,
        SaltAnions::Sulphate,
        SaltAnions::Sulphide,
        SaltAnions::Sulphite,
        SaltAnions::Carbonate,
        SaltAnions::Bicarbonate,
        SaltAnions::Nitrate,
        SaltAnions::Nitrite,
        SaltAnions::Chloride,
        SaltAnions::Bromide,
        SaltAnions::Iodide,
        SaltAnions::Hydroxide,
    ];

    pub fn is_acidic(anion: SaltAnions) -> bool {
        match anion {
            SaltAnions::Hydroxide => false,
            SaltAnions::Carbonate => false,
            SaltAnions::Bicarbonate => false,
            SaltAnions::Sulphide => false,
            _ => true,
        }
    }

    pub fn get_valency(anion: SaltAnions) -> u32 {
        match anion {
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
}

#[derive(Debug, Clone, Copy)]
pub enum SaltCations {
    Sodium,
    Potassium,
    Calcium,
    Barium,
    Magnesium,
}

impl SaltCations {
    const CATIONS: [SaltCations; 5] = [
        SaltCations::Sodium,
        SaltCations::Potassium,
        SaltCations::Calcium,
        SaltCations::Barium,
        SaltCations::Magnesium
    ];

    pub fn get_valency(anion: SaltCations) -> u32 {
        match anion {
            SaltCations::Sodium => 1,
            SaltCations::Potassium => 1,
            _ => 2,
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
        Self {
            cation: SaltCations::random(),
            anion: SaltAnions::random(),
        }
    }
}