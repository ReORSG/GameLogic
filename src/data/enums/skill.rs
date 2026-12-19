use crate::Error;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum SkillEffectID {
    #[default]
    Buff = 0,
    Debuff = 1,
    StatusAbnormality = 2,
    Heal = 3,
    Attack = 4,
    /// Internal marker for a string-code effect without a wire SkillEffectID.
    Special,
}
impl TryFrom<u32> for SkillEffectID {
    type Error = Error;
    fn try_from(value: u32) -> Result<Self, Error> {
        match value {
            0 => Ok(Self::Buff),
            1 => Ok(Self::Debuff),
            2 => Ok(Self::StatusAbnormality),
            3 => Ok(Self::Heal),
            4 => Ok(Self::Attack),
            _ => Err(Error::InvalidValue("SkillEffectID")),
        }
    }
}

wire_enum! {
    SkillDamageValueType {
        Rate = 0,
        Fixed = 1,
    }
}

wire_enum! {
    SkillTargetSide {
        Ally = 0,
        Enemy = 1,
        SelfTarget = 2,
    }
}

wire_enum! {
    SkillTargetRange {
        All = 0,
        Single = 1,
        Random = 2,
        VerticalColumn = 3,
        HorizontalRow = 4,
        XShape = 5,
        CrossShape = 6,
    }
}

wire_enum! {
    SkillTargetConditionID {
        None = 0,
        Buffed = 1,
        Debuffed = 2,
        Hp25PercentOrBelow = 3,
        StatusAbnormality = 4,
    }
}

wire_enum! {
    SkillStatTarget {
        None = 0,
        Attack = 1,
        Defense = 2,
        AttackDefense = 3,
    }
}
