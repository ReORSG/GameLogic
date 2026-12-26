use crate::pseudorandom::Random;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    SkillGaugeUp,
    DamageOneAndHalf,
    DamageDouble,
}

impl Panel {
    pub fn tray_type(self) -> u8 {
        match self {
            Self::None => 0,
            Self::SkillGaugeUp => 1,
            Self::DamageOneAndHalf => 5,
            Self::DamageDouble => 6,
        }
    }
    pub fn draw(random: &mut Random) -> Self {
        const EFFECT_COUNT: u32 = 4;
        match random.next_bounded(EFFECT_COUNT) {
            0 => Self::None,
            1 => Self::SkillGaugeUp,
            2 => Self::DamageOneAndHalf,
            _ => Self::DamageDouble,
        }
    }
}
