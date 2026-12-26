//! Logical enums from Specifications/design/system/game_types.proto.
// Keep the numeric representation and accepted wire values in one declaration.
// The first listed variant is the default. Internal-only variants use a separate definition.
macro_rules! wire_enum {
    ($name:ident { $first:ident = $default:literal, $($variant:ident = $id:literal,)* }) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u32)]
        pub enum $name {
            #[default]
            $first = $default,
            $($variant = $id,)*
        }

        impl TryFrom<u32> for $name {
            type Error = crate::Error;

            fn try_from(value: u32) -> Result<Self, Self::Error> {
                match value {
                    $default => Ok(Self::$first),
                    $($id => Ok(Self::$variant),)*
                    _ => Err(crate::Error::InvalidValue(stringify!($name))),
                }
            }
        }
    };
}

mod ability;
pub use ability::{
    AbilityAvoidanceType, AbilityConditionID, AbilityEffectID, AbilityTarget, AbilityTurnTiming,
};
mod character;
pub use character::{CharacterAttribute, Rarity, SpeedRank};
mod party;
pub use party::{FormationConditionID, PartyRank};
mod skill;
pub use skill::{
    SkillDamageValueType, SkillEffectID, SkillStatTarget, SkillTargetConditionID, SkillTargetRange,
    SkillTargetSide,
};
mod status;
pub use status::{BuffDebuffState, StatusAbnormalityID};
mod tactics;
pub use tactics::{
    TacticsBattleSpecialTrigger, TacticsBattleSpecialType, TacticsCategory,
    TacticsCountConsumeTrigger, TacticsEffectID, TacticsEndType, TacticsHpRecoveryType,
    TacticsTarget, TacticsUseCondition,
};
